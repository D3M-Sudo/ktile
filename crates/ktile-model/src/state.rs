use std::collections::{BTreeMap, BTreeSet};

use crate::{
    DomainError, DomainResult, GroupId, Monitor, MonitorId, Profile, ProfileId, RelationKind,
    RuleAction, RuleScope, RuleSet, Window, WindowId, WindowManagement, WindowRelation, Workspace,
    WorkspaceId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowGroupKind {
    MasterStack,
    Grid,
    Custom,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowGroup {
    pub id: GroupId,
    pub kind: WindowGroupKind,
    pub members: Vec<WindowId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DesktopState {
    pub windows: BTreeMap<WindowId, Window>,
    pub workspaces: BTreeMap<WorkspaceId, Workspace>,
    pub monitors: BTreeMap<MonitorId, Monitor>,
    pub groups: BTreeMap<GroupId, WindowGroup>,
    pub profiles: BTreeMap<ProfileId, Profile>,
    pub active_profile: Option<ProfileId>,
    pub relations: Vec<WindowRelation>,
    pub active_window: Option<WindowId>,
    pub active_workspace_by_monitor: BTreeMap<MonitorId, WorkspaceId>,
}
impl DesktopState {
    /// Apply to a cloned snapshot; publish only if the resulting state is valid.
    pub fn transact<T>(
        &mut self,
        operation: impl FnOnce(&mut DesktopState) -> DomainResult<T>,
    ) -> DomainResult<T> {
        let mut candidate = self.clone();
        let result = operation(&mut candidate)?;
        candidate.validate()?;
        *self = candidate;
        Ok(result)
    }
    pub fn set_window_mode(
        &mut self,
        id: WindowId,
        mode: crate::WindowMode,
        floating_geometry: Option<crate::Rect>,
        session_identifier: impl Into<String>,
    ) -> DomainResult<()> {
        let session_identifier = session_identifier.into();
        if session_identifier.trim().is_empty() {
            return Err(DomainError::InvalidTransition(
                "manual override requires a session identifier",
            ));
        }
        self.transact(|state| {
            let window = state
                .windows
                .get_mut(&id)
                .ok_or(DomainError::MissingWindow)?;
            match (&window.management, mode) {
                (crate::WindowManagement::Excluded(_), _)
                | (crate::WindowManagement::Unmanaged(_), _) => {
                    return Err(DomainError::InvalidTransition(
                        "excluded or unmanaged windows cannot be manually tiled",
                    ));
                }
                (crate::WindowManagement::Tiled, crate::WindowMode::Floating) => {
                    let geometry = floating_geometry.ok_or(DomainError::InvalidTransition(
                        "floating transition requires a geometry",
                    ))?;
                    window.management = crate::WindowManagement::Floating(crate::FloatingState {
                        geometry,
                        reason: crate::FloatingReason::UserChoice,
                        origin: crate::FloatingOrigin::Manual,
                    });
                    window.geometry = geometry;
                }
                (crate::WindowManagement::Floating(_), crate::WindowMode::Floating) => {
                    let geometry = floating_geometry.unwrap_or_else(|| match &window.management {
                        crate::WindowManagement::Floating(current) => current.geometry,
                        _ => unreachable!(),
                    });
                    geometry.validate()?;
                    window.geometry = geometry;
                    window.management = crate::WindowManagement::Floating(crate::FloatingState {
                        geometry,
                        reason: crate::FloatingReason::UserChoice,
                        origin: crate::FloatingOrigin::Manual,
                    });
                }
                (crate::WindowManagement::Floating(_), crate::WindowMode::Tiled) => {
                    window.management = crate::WindowManagement::Tiled;
                }
                _ => {}
            }
            window.set_manual_override(mode, session_identifier);
            if let Some(desired) = window.desired.as_mut() {
                desired.mode = mode;
                if mode == crate::WindowMode::Floating {
                    if let Some(geometry) = floating_geometry {
                        desired.geometry = geometry;
                    } else if let WindowManagement::Floating(current) = &window.management {
                        desired.geometry = current.geometry;
                    }
                }
            }
            Ok(())
        })
    }

    pub fn insert_window(&mut self, window: Window) -> DomainResult<()> {
        self.transact(|s| {
            if s.windows.contains_key(&window.id) {
                return Err(DomainError::DuplicateEntity);
            }
            s.windows.insert(window.id, window);
            Ok(())
        })
    }
    pub fn remove_window(&mut self, id: WindowId) -> DomainResult<Window> {
        self.transact(|s| {
            let removed = s.windows.remove(&id).ok_or(DomainError::MissingWindow)?;
            s.relations.retain(|r| r.from != id && r.to != id);
            for group in s.groups.values_mut() {
                group.members.retain(|member| *member != id);
            }
            if s.active_window == Some(id) {
                s.active_window = None;
            }
            Ok(removed)
        })
    }
    pub fn reassign_removed_monitor(&mut self, removed: MonitorId) -> DomainResult<MonitorId> {
        self.transact(|s| {
            let source = s
                .monitors
                .get(&removed)
                .ok_or(DomainError::MissingMonitor)?;
            if !source.available {
                return Err(DomainError::MissingMonitor);
            }
            let target = s
                .monitors
                .values()
                .find(|m| m.available && m.primary && m.id != removed)
                .or_else(|| s.monitors.values().find(|m| m.available && m.id != removed))
                .map(|m| m.id)
                .ok_or(DomainError::MissingPrimaryMonitor)?;
            for window in s.windows.values_mut() {
                if window.monitor == removed {
                    window.monitor = target;
                    if let Some(desired) = window.desired.as_mut() {
                        desired.monitor = target;
                    }
                }
            }
            s.active_workspace_by_monitor.remove(&removed);
            let monitor = s
                .monitors
                .get_mut(&removed)
                .expect("source monitor existence checked before reassignment");
            monitor.available = false;
            monitor.primary = false;
            if let Some(target_monitor) = s.monitors.get_mut(&target) {
                target_monitor.primary = true;
            }
            Ok(target)
        })
    }
    pub fn validate(&self) -> DomainResult<()> {
        if self
            .monitors
            .values()
            .filter(|m| m.available && m.primary)
            .count()
            > 1
        {
            return Err(DomainError::DuplicatePrimaryMonitor);
        }
        for (id, workspace) in &self.workspaces {
            if *id != workspace.id || workspace.name.trim().is_empty() {
                return Err(DomainError::InvalidTransition(
                    "workspace map key/id mismatch or empty name",
                ));
            }
        }
        for (id, monitor) in &self.monitors {
            if *id != monitor.id {
                return Err(DomainError::InvalidMonitorGeometry(
                    "monitor map key must match monitor id",
                ));
            }
            monitor.validate()?;
        }
        for (id, profile) in &self.profiles {
            if *id != profile.id {
                return Err(DomainError::MissingProfile);
            }
            profile.validate()?;
            self.validate_rules(&profile.rules)?;
        }
        for (id, window) in &self.windows {
            if *id != window.id {
                return Err(DomainError::InvalidTransition(
                    "window map key must match window id",
                ));
            }
            window.validate()?;
            if !self
                .workspaces
                .get(&window.workspace)
                .is_some_and(|w| w.available)
            {
                return Err(DomainError::MissingWorkspace);
            }
            if !self
                .monitors
                .get(&window.monitor)
                .is_some_and(|m| m.available)
            {
                return Err(DomainError::MissingMonitor);
            }
            if let Some(desired) = &window.desired {
                if !self
                    .workspaces
                    .get(&desired.workspace)
                    .is_some_and(|w| w.available)
                {
                    return Err(DomainError::MissingWorkspace);
                }
                if !self
                    .monitors
                    .get(&desired.monitor)
                    .is_some_and(|m| m.available)
                {
                    return Err(DomainError::MissingMonitor);
                }
                if let Some(group) = desired.group
                    && !self.groups.contains_key(&group)
                {
                    return Err(DomainError::MissingGroup);
                }
            }
            if let Some(group) = window.group
                && !self
                    .groups
                    .get(&group)
                    .is_some_and(|g| g.members.contains(&window.id))
            {
                return Err(DomainError::InvalidGroup);
            }
        }
        for (id, group) in &self.groups {
            if *id != group.id {
                return Err(DomainError::InvalidGroup);
            }
            let mut unique = BTreeSet::new();
            for member in &group.members {
                if !unique.insert(*member)
                    || !self
                        .windows
                        .get(member)
                        .is_some_and(|w| w.group == Some(*id))
                {
                    return Err(DomainError::InvalidGroup);
                }
            }
        }
        if let Some(active) = self.active_window
            && !self.windows.contains_key(&active)
        {
            return Err(DomainError::MissingWindow);
        }
        if let Some(profile) = self.active_profile
            && !self.profiles.get(&profile).is_some_and(|p| p.enabled)
        {
            return Err(DomainError::MissingProfile);
        }
        for (monitor, workspace) in &self.active_workspace_by_monitor {
            if !self.monitors.get(monitor).is_some_and(|m| m.available)
                || !self.workspaces.get(workspace).is_some_and(|w| w.available)
            {
                return Err(DomainError::InvalidActiveWorkspace);
            }
        }
        self.validate_relations()
    }
    fn validate_rules(&self, rules: &RuleSet) -> DomainResult<()> {
        rules.validate()?;
        for rule in &rules.rules {
            match rule.scope {
                RuleScope::Workspace(id)
                    if !self.workspaces.get(&id).is_some_and(|w| w.available) =>
                {
                    return Err(DomainError::MissingWorkspace);
                }
                RuleScope::Monitor(id) if !self.monitors.get(&id).is_some_and(|m| m.available) => {
                    return Err(DomainError::MissingMonitor);
                }
                RuleScope::Profile(id) if !self.profiles.get(&id).is_some_and(|p| p.enabled) => {
                    return Err(DomainError::MissingProfile);
                }
                _ => {}
            }
            for action in &rule.actions {
                match action {
                    RuleAction::AssignWorkspace(id)
                        if !self.workspaces.get(id).is_some_and(|w| w.available) =>
                    {
                        return Err(DomainError::MissingWorkspace);
                    }
                    RuleAction::AssignMonitor(id)
                        if !self.monitors.get(id).is_some_and(|m| m.available) =>
                    {
                        return Err(DomainError::MissingMonitor);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
    fn validate_relations(&self) -> DomainResult<()> {
        let mut parents = BTreeMap::new();
        let mut unique = BTreeSet::new();
        for relation in &self.relations {
            if relation.from == relation.to
                || !self.windows.contains_key(&relation.from)
                || !self.windows.contains_key(&relation.to)
                || !unique.insert(*relation)
            {
                return Err(DomainError::InvalidRelation);
            }
            if matches!(
                relation.kind,
                RelationKind::OwnedBy | RelationKind::TransientFor
            ) && parents.insert(relation.from, relation.to).is_some()
            {
                return Err(DomainError::InvalidRelation);
            }
        }
        for start in parents.keys() {
            let mut seen = BTreeSet::new();
            let mut current = *start;
            while let Some(parent) = parents.get(&current) {
                if !seen.insert(current) || parent == start {
                    return Err(DomainError::RelationCycle);
                }
                current = *parent;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AppliedState, BackendWindowRef, FloatingOrigin, FloatingReason, FloatingState, Generation,
        MonitorGeometry, ObservedWindowState, Orientation, Point, Profile, ProfilePreferences,
        Rect, RuleAction, RuleId, RuleMatcher, RuleScope, RuleSet, Scale, Size, SizeConstraints,
        WindowClassification, WindowManagement, WindowMode, WindowRule,
    };

    fn base_state() -> DesktopState {
        let mut s = DesktopState::default();
        s.workspaces.insert(
            WorkspaceId(1),
            Workspace {
                id: WorkspaceId(1),
                name: "Workspace 1".into(),
                backend_index: 0,
                available: true,
                preferences: Default::default(),
            },
        );
        s.monitors.insert(
            MonitorId(1),
            Monitor {
                id: MonitorId(1),
                backend_identifier: "monitor-1".into(),
                geometry: MonitorGeometry {
                    global_origin: Point::new(0, 0),
                    size: Size::new(1920, 1080).unwrap(),
                    work_area: Rect::new(0, 0, 1920, 1040).unwrap(),
                },
                scale: Scale::new(1, 1).unwrap(),
                orientation: Orientation::Normal,
                primary: true,
                available: true,
                preferences: Default::default(),
            },
        );
        s
    }
    fn window() -> Window {
        Window {
            id: WindowId(1),
            backend_ref: BackendWindowRef {
                backend_identifier: "x11".into(),
                native_identifier: "0x123".into(),
                generation: Generation(1),
            },
            workspace: WorkspaceId(1),
            monitor: MonitorId(1),
            geometry: Rect::new(0, 0, 800, 600).unwrap(),
            constraints: SizeConstraints::default(),
            classification: WindowClassification::default(),
            management: WindowManagement::Tiled,
            observed: ObservedWindowState::default(),
            desired: None,
            applied: AppliedState::Unknown,
            manual_override: None,
            group: None,
            order: 0,
        }
    }
    #[test]
    fn rejected_transaction_is_atomic() {
        let mut s = base_state();
        s.insert_window(window()).unwrap();
        let before = s.clone();
        let result = s.transact(|candidate| {
            candidate.windows.get_mut(&WindowId(1)).unwrap().workspace = WorkspaceId(999);
            Ok(())
        });
        assert_eq!(result, Err(DomainError::MissingWorkspace));
        assert_eq!(s, before);
    }
    #[test]
    fn removing_window_cleans_focus_and_relations() {
        let mut s = base_state();
        s.insert_window(window()).unwrap();
        s.active_window = Some(WindowId(1));
        assert!(s.remove_window(WindowId(1)).is_ok());
        assert_eq!(s.active_window, None);
    }
    #[test]
    fn backend_generation_rejects_stale_events() {
        let w = window();
        let stale = BackendWindowRef {
            backend_identifier: "x11".into(),
            native_identifier: "0x123".into(),
            generation: Generation(0),
        };
        assert!(!w.accepts_backend_event(&stale));
    }
    #[test]
    fn disconnected_monitor_reassignment_is_transactional() {
        let mut s = base_state();
        s.monitors.insert(
            MonitorId(2),
            Monitor {
                id: MonitorId(2),
                backend_identifier: "monitor-2".into(),
                geometry: MonitorGeometry {
                    global_origin: Point::new(1920, 0),
                    size: Size::new(1280, 1024).unwrap(),
                    work_area: Rect::new(0, 0, 1280, 984).unwrap(),
                },
                scale: Scale::new(1, 1).unwrap(),
                orientation: Orientation::Normal,
                primary: false,
                available: true,
                preferences: Default::default(),
            },
        );
        let mut w = window();
        w.monitor = MonitorId(2);
        s.insert_window(w).unwrap();
        assert_eq!(s.reassign_removed_monitor(MonitorId(2)), Ok(MonitorId(1)));
        assert_eq!(s.windows[&WindowId(1)].monitor, MonitorId(1));
    }
    #[test]
    fn rule_validation_rejects_empty_matcher_and_invalid_references() {
        let mut state = base_state();
        let invalid = WindowRule {
            id: RuleId(1),
            enabled: true,
            priority: 1,
            configuration_order: 0,
            scope: RuleScope::Global,
            matcher: RuleMatcher::default(),
            actions: vec![RuleAction::AssignWorkspace(WorkspaceId(99))],
        };
        state.profiles.insert(
            ProfileId(1),
            Profile {
                id: ProfileId(1),
                name: "Default".into(),
                enabled: true,
                preferences: ProfilePreferences::default(),
                rules: RuleSet {
                    rules: vec![invalid],
                },
            },
        );
        assert_eq!(state.validate(), Err(DomainError::EmptyRuleMatcher));
        let valid_matcher = RuleMatcher {
            app_class: Some("editor".into()),
            ..Default::default()
        };
        state.profiles.get_mut(&ProfileId(1)).unwrap().rules = RuleSet {
            rules: vec![WindowRule {
                id: RuleId(2),
                enabled: true,
                priority: 1,
                configuration_order: 0,
                scope: RuleScope::Global,
                matcher: valid_matcher,
                actions: vec![RuleAction::AssignWorkspace(WorkspaceId(99))],
            }],
        };
        assert_eq!(state.validate(), Err(DomainError::MissingWorkspace));
    }

    #[test]
    fn profile_and_map_identity_invariants_are_enforced() {
        let mut state = base_state();
        state.profiles.insert(
            ProfileId(1),
            Profile {
                id: ProfileId(1),
                name: "  ".into(),
                enabled: true,
                preferences: ProfilePreferences::default(),
                rules: RuleSet::default(),
            },
        );
        assert!(state.validate().is_err());
        let mut state = base_state();
        state.workspaces.insert(
            WorkspaceId(2),
            Workspace {
                id: WorkspaceId(1),
                name: "Mismatch".into(),
                backend_index: 1,
                available: true,
                preferences: Default::default(),
            },
        );
        assert!(state.validate().is_err());
    }

    #[test]
    fn group_members_must_be_unique_and_reciprocal() {
        let mut state = base_state();
        state.insert_window(window()).unwrap();
        state.groups.insert(
            GroupId(1),
            WindowGroup {
                id: GroupId(1),
                kind: WindowGroupKind::Grid,
                members: vec![WindowId(1), WindowId(1)],
            },
        );
        assert_eq!(state.validate(), Err(DomainError::InvalidGroup));
    }

    #[test]
    fn relation_cycles_and_duplicate_relations_are_rejected() {
        let mut state = base_state();
        state.insert_window(window()).unwrap();
        let mut second = window();
        second.id = WindowId(2);
        second.backend_ref.native_identifier = "0x2".into();
        state.insert_window(second).unwrap();
        state.relations = vec![
            WindowRelation {
                from: WindowId(1),
                to: WindowId(2),
                kind: RelationKind::OwnedBy,
            },
            WindowRelation {
                from: WindowId(2),
                to: WindowId(1),
                kind: RelationKind::OwnedBy,
            },
        ];
        assert_eq!(state.validate(), Err(DomainError::RelationCycle));
        state.relations.push(state.relations[0]);
        assert_eq!(state.validate(), Err(DomainError::InvalidRelation));
    }

    #[test]
    fn floating_to_floating_updates_geometry_and_desired_state() {
        let mut state = base_state();
        let mut item = window();
        let first = Rect::new(10, 10, 500, 400).unwrap();
        item.geometry = first;
        item.management = WindowManagement::Floating(FloatingState {
            geometry: first,
            reason: FloatingReason::UserChoice,
            origin: FloatingOrigin::Manual,
        });
        item.desired = Some(crate::DesiredWindowState {
            mode: WindowMode::Floating,
            geometry: first,
            workspace: WorkspaceId(1),
            monitor: MonitorId(1),
            group: None,
            order: 0,
        });
        state.insert_window(item).unwrap();
        let second = Rect::new(20, 30, 600, 450).unwrap();
        state
            .set_window_mode(WindowId(1), WindowMode::Floating, Some(second), "session")
            .unwrap();
        let updated = &state.windows[&WindowId(1)];
        assert_eq!(updated.geometry, second);
        assert!(
            matches!(&updated.management, WindowManagement::Floating(f) if f.geometry == second)
        );
        assert_eq!(updated.desired.as_ref().unwrap().geometry, second);
    }

    #[test]
    fn manual_override_requires_nonempty_session_and_is_atomic() {
        let mut state = base_state();
        state.insert_window(window()).unwrap();
        let before = state.clone();
        assert!(
            state
                .set_window_mode(
                    WindowId(1),
                    WindowMode::Floating,
                    Some(Rect::new(0, 0, 20, 20).unwrap()),
                    " "
                )
                .is_err()
        );
        assert_eq!(state, before);
    }

    #[test]
    fn monitor_reassignment_rejects_missing_or_unavailable_source_atomically() {
        let mut state = base_state();
        let before = state.clone();
        assert_eq!(
            state.reassign_removed_monitor(MonitorId(99)),
            Err(DomainError::MissingMonitor)
        );
        assert_eq!(state, before);

        state.monitors.get_mut(&MonitorId(1)).unwrap().available = false;
        let before = state.clone();
        assert_eq!(
            state.reassign_removed_monitor(MonitorId(1)),
            Err(DomainError::MissingMonitor)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn monitor_reassignment_without_replacement_is_atomic() {
        let mut state = base_state();
        state.insert_window(window()).unwrap();
        let before = state.clone();
        assert_eq!(
            state.reassign_removed_monitor(MonitorId(1)),
            Err(DomainError::MissingPrimaryMonitor)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn removing_primary_monitor_promotes_an_available_replacement() {
        let mut state = base_state();
        state.monitors.insert(
            MonitorId(2),
            Monitor {
                id: MonitorId(2),
                backend_identifier: "monitor-2".into(),
                geometry: MonitorGeometry {
                    global_origin: Point::new(1920, 0),
                    size: Size::new(1280, 1024).unwrap(),
                    work_area: Rect::new(0, 0, 1280, 984).unwrap(),
                },
                scale: Scale::new(1, 1).unwrap(),
                orientation: Orientation::Normal,
                primary: false,
                available: true,
                preferences: Default::default(),
            },
        );
        assert_eq!(
            state.reassign_removed_monitor(MonitorId(1)),
            Ok(MonitorId(2))
        );
        assert!(!state.monitors[&MonitorId(1)].available);
        assert!(state.monitors[&MonitorId(2)].available);
        assert!(state.monitors[&MonitorId(2)].primary);
        assert_eq!(
            state
                .monitors
                .values()
                .filter(|m| m.available && m.primary)
                .count(),
            1
        );
    }

    #[test]
    fn tiled_to_floating_updates_management_desired_state_and_override() {
        let mut state = base_state();
        let mut item = window();
        item.desired = Some(crate::DesiredWindowState {
            mode: WindowMode::Tiled,
            geometry: item.geometry,
            workspace: WorkspaceId(1),
            monitor: MonitorId(1),
            group: None,
            order: 0,
        });
        state.insert_window(item).unwrap();

        let floating_geometry = Rect::new(40, 50, 640, 480).unwrap();
        state
            .set_window_mode(
                WindowId(1),
                WindowMode::Floating,
                Some(floating_geometry),
                "test-session",
            )
            .unwrap();

        let updated = &state.windows[&WindowId(1)];
        assert_eq!(updated.geometry, floating_geometry);
        assert!(matches!(
            &updated.management,
            WindowManagement::Floating(value) if value.geometry == floating_geometry
        ));
        let desired = updated.desired.as_ref().unwrap();
        assert_eq!(desired.mode, WindowMode::Floating);
        assert_eq!(desired.geometry, floating_geometry);
        let manual_override = updated.manual_override.as_ref().unwrap();
        assert_eq!(manual_override.mode, WindowMode::Floating);
        assert_eq!(manual_override.session_identifier, "test-session");
    }

    #[test]
    fn floating_to_tiled_updates_desired_state_and_override() {
        let mut state = base_state();
        let mut item = window();
        let geometry = Rect::new(30, 40, 700, 500).unwrap();
        item.geometry = geometry;
        item.management = WindowManagement::Floating(FloatingState {
            geometry,
            reason: FloatingReason::UserChoice,
            origin: FloatingOrigin::Manual,
        });
        item.desired = Some(crate::DesiredWindowState {
            mode: WindowMode::Floating,
            geometry,
            workspace: WorkspaceId(1),
            monitor: MonitorId(1),
            group: None,
            order: 0,
        });
        state.insert_window(item).unwrap();

        state
            .set_window_mode(WindowId(1), WindowMode::Tiled, None, "test-session")
            .unwrap();

        let updated = &state.windows[&WindowId(1)];
        assert_eq!(updated.management, WindowManagement::Tiled);
        assert_eq!(updated.desired.as_ref().unwrap().mode, WindowMode::Tiled);
        assert_eq!(updated.geometry, geometry);
        let manual_override = updated.manual_override.as_ref().unwrap();
        assert_eq!(manual_override.mode, WindowMode::Tiled);
        assert_eq!(manual_override.session_identifier, "test-session");
    }

    #[test]
    fn tiled_to_floating_requires_geometry_and_is_atomic() {
        let mut state = base_state();
        state.insert_window(window()).unwrap();
        let before = state.clone();

        assert_eq!(
            state.set_window_mode(WindowId(1), WindowMode::Floating, None, "test-session"),
            Err(DomainError::InvalidTransition(
                "floating transition requires a geometry"
            ))
        );
        assert_eq!(state, before);
    }

    #[test]
    fn mode_change_rejects_missing_window_atomically() {
        let mut state = base_state();
        let before = state.clone();

        assert_eq!(
            state.set_window_mode(WindowId(99), WindowMode::Tiled, None, "test-session"),
            Err(DomainError::MissingWindow)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn excluded_and_unmanaged_windows_reject_manual_mode_changes() {
        for management in [
            WindowManagement::Excluded(crate::ExclusionReason::UserRule),
            WindowManagement::Unmanaged(crate::UnmanagedReason::BackendIncompatible),
        ] {
            let mut state = base_state();
            let mut item = window();
            item.management = management;
            state.insert_window(item).unwrap();
            let before = state.clone();

            assert_eq!(
                state.set_window_mode(
                    WindowId(1),
                    WindowMode::Floating,
                    Some(Rect::new(10, 10, 400, 300).unwrap()),
                    "test-session",
                ),
                Err(DomainError::InvalidTransition(
                    "excluded or unmanaged windows cannot be manually tiled"
                ))
            );
            assert_eq!(state, before);
        }
    }

    #[test]
    fn operation_error_does_not_publish_transaction_candidate() {
        let mut state = base_state();
        state.insert_window(window()).unwrap();
        let before = state.clone();

        let result = state.transact(|candidate| {
            candidate.active_window = Some(WindowId(1));
            Err::<(), _>(DomainError::MissingMonitor)
        });

        assert_eq!(result, Err(DomainError::MissingMonitor));
        assert_eq!(state, before);
    }

}
