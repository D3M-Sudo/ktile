use crate::{DomainError, DomainResult, MonitorId, ProfileId, RuleId, Window, WindowMode, WindowType, WorkspaceId};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleMatcher {
    pub app_class: Option<String>,
    pub app_instance: Option<String>,
    pub window_type: Option<WindowType>,
}
impl RuleMatcher {
    pub fn validate(&self) -> DomainResult<()> {
        if self.app_class.as_deref().is_none_or(|v| v.trim().is_empty()) && self.app_instance.as_deref().is_none_or(|v| v.trim().is_empty()) && self.window_type.is_none() {
            return Err(DomainError::EmptyRuleMatcher);
        }
        Ok(())
    }
    pub fn matches(&self, window: &Window) -> bool {
        self.validate().is_ok()
            && self.app_class.as_ref().is_none_or(|v| window.classification.app_class.as_ref() == Some(v))
            && self.app_instance.as_ref().is_none_or(|v| window.classification.app_instance.as_ref() == Some(v))
            && self.window_type.is_none_or(|v| window.classification.window_type == Some(v))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleScope { Global, Workspace(WorkspaceId), Monitor(MonitorId), Profile(ProfileId) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleContext { pub workspace: WorkspaceId, pub monitor: MonitorId, pub profile: Option<ProfileId> }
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
pub enum RuleAction { SetMode(WindowMode), AssignWorkspace(WorkspaceId), AssignMonitor(MonitorId) }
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
            return Err(DomainError::InvalidTransition("a window rule must define at least one action"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleSet { pub rules: Vec<WindowRule> }
impl RuleSet {
    pub fn validate(&self) -> DomainResult<()> {
        let mut ids = std::collections::BTreeSet::new();
        for rule in &self.rules { if !ids.insert(rule.id) { return Err(DomainError::DuplicateEntity); } rule.validate()?; }
        Ok(())
    }
    pub fn resolve(&self, window: &Window, context: RuleContext) -> Option<&WindowRule> {
        self.rules.iter()
            .filter(|r| r.enabled && r.scope.matches(context) && r.matcher.matches(window))
            .min_by(|a, b| b.priority.cmp(&a.priority)
                .then_with(|| a.configuration_order.cmp(&b.configuration_order))
                .then_with(|| a.id.cmp(&b.id)))
    }
}
