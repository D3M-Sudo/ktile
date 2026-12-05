use crate::{
    DomainError, DomainResult, MonitorId, ProfileId, RuleId, Window, WindowMode, WindowType,
    WorkspaceId,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleMatcher {
    pub app_class: Option<String>,
    pub app_instance: Option<String>,
    pub window_type: Option<WindowType>,
}
impl RuleMatcher {
    pub fn validate(&self) -> DomainResult<()> {
        let has_class = self
            .app_class
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        let has_instance = self
            .app_instance
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        if self
            .app_class
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
            || self
                .app_instance
                .as_deref()
                .is_some_and(|value| value.trim().is_empty())
            || (!has_class && !has_instance && self.window_type.is_none())
        {
            return Err(DomainError::EmptyRuleMatcher);
        }
        Ok(())
    }
    pub fn matches(&self, window: &Window) -> bool {
        self.validate().is_ok()
            && self
                .app_class
                .as_ref()
                .is_none_or(|v| window.classification.app_class.as_ref() == Some(v))
            && self
                .app_instance
                .as_ref()
                .is_none_or(|v| window.classification.app_instance.as_ref() == Some(v))
            && self
                .window_type
                .is_none_or(|v| window.classification.window_type == Some(v))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleScope {
    Global,
    Workspace(WorkspaceId),
    Monitor(MonitorId),
    Profile(ProfileId),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleContext {
    pub workspace: WorkspaceId,
    pub monitor: MonitorId,
    pub profile: Option<ProfileId>,
}
impl RuleScope {
    pub fn matches(self, context: RuleContext) -> bool {
        match self {
            Self::Global => true,
            Self::Workspace(id) => id == context.workspace,
            Self::Monitor(id) => id == context.monitor,
            Self::Profile(id) => context.profile == Some(id),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleAction {
    SetMode(WindowMode),
    AssignWorkspace(WorkspaceId),
    AssignMonitor(MonitorId),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowRule {
    pub id: RuleId,
    pub enabled: bool,
    /// Higher priority values are evaluated first.
    pub priority: i32,
    /// Lower configuration order wins when priorities are equal.
    pub configuration_order: u32,
    pub scope: RuleScope,
    pub matcher: RuleMatcher,
    pub actions: Vec<RuleAction>,
}
impl WindowRule {
    pub fn validate(&self) -> DomainResult<()> {
        self.matcher.validate()?;
        if self.actions.is_empty() {
            return Err(DomainError::InvalidTransition(
                "a window rule must define at least one action",
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleSet {
    pub rules: Vec<WindowRule>,
}
impl RuleSet {
    pub fn validate(&self) -> DomainResult<()> {
        let mut ids = std::collections::BTreeSet::new();
        for rule in &self.rules {
            if !ids.insert(rule.id) {
                return Err(DomainError::DuplicateEntity);
            }
            rule.validate()?;
        }
        Ok(())
    }
    pub fn resolve(&self, window: &Window, context: RuleContext) -> Option<&WindowRule> {
        self.rules
            .iter()
            .filter(|r| {
                r.enabled
                    && r.validate().is_ok()
                    && r.scope.matches(context)
                    && r.matcher.matches(window)
            })
            .min_by(|a, b| {
                b.priority
                    .cmp(&a.priority)
                    .then_with(|| a.configuration_order.cmp(&b.configuration_order))
                    .then_with(|| a.id.cmp(&b.id))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matcher_rejects_blank_optional_criteria_even_when_another_is_present() {
        let matcher = RuleMatcher {
            app_class: Some("  ".into()),
            app_instance: Some("editor".into()),
            window_type: None,
        };
        assert_eq!(matcher.validate(), Err(DomainError::EmptyRuleMatcher));
    }

    #[test]
    fn matcher_requires_at_least_one_nonblank_criterion() {
        assert_eq!(
            RuleMatcher::default().validate(),
            Err(DomainError::EmptyRuleMatcher)
        );
        assert!(
            RuleMatcher {
                app_class: Some("editor".into()),
                ..Default::default()
            }
            .validate()
            .is_ok()
        );
    }
}
