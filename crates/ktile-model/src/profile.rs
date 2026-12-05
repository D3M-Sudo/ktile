use crate::{DomainError, DomainResult, ProfileId, RuleSet};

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

impl Profile {
    pub fn validate(&self) -> DomainResult<()> {
        if self.name.trim().is_empty() {
            return Err(DomainError::InvalidTransition(
                "profile name must not be empty",
            ));
        }
        if self
            .preferences
            .default_layout
            .as_deref()
            .is_some_and(|v| v.trim().is_empty())
        {
            return Err(DomainError::InvalidTransition(
                "default layout identifier must not be empty",
            ));
        }
        self.rules.validate()
    }
}
