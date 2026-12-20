//! Backend-independent, validated contracts for layout algorithms.
//!
//! This crate contains pure layout algorithms and validated contracts, with no window-management I/O.

mod algorithms;
pub use algorithms::BuiltinLayout;

use ktile_model::{GroupId, Ratio, Rect, SizeConstraints, WindowId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LayoutId(String);

impl LayoutId {
    pub fn new(value: impl Into<String>) -> Result<Self, LayoutError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(LayoutError::EmptyLayoutId);
        }
        Ok(Self(value))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Monitor-local screen bounds and usable work area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutBounds {
    pub screen_bounds: Rect,
    pub work_area: Rect,
}

impl LayoutBounds {
    pub fn validate(&self) -> Result<(), LayoutError> {
        self.screen_bounds
            .validate()
            .map_err(|_| LayoutError::InvalidScreenBounds)?;
        self.work_area
            .validate()
            .map_err(|_| LayoutError::InvalidWorkArea)?;
        if !contains(self.screen_bounds, self.work_area) {
            return Err(LayoutError::WorkAreaOutsideScreen);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MasterStackOrientation {
    VerticalLeft,
    VerticalRight,
    HorizontalTop,
    HorizontalBottom,
}

/// Typed, backend-independent options for a layout family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutConfig {
    MasterStack(MasterStackConfig),
    Maximized(MaximizedConfig),
    Fullscreen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MasterStackConfig {
    pub orientation: MasterStackOrientation,
    pub master_capacity: u32,
    pub slave_capacity: u32,
    /// Fraction of the usable axis assigned to the master region.
    pub master_ratio: Ratio,
    /// Resolved relative weights keyed by window identity within the master region.
    pub master_proportions: BTreeMap<WindowId, Ratio>,
    /// Resolved relative weights keyed by window identity within the slave region.
    pub slave_proportions: BTreeMap<WindowId, Ratio>,
    pub inner_gap: u32,
    pub outer_gap: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MaximizedConfig {
    pub outer_gap: u32,
}

impl MasterStackConfig {
    pub fn validate(&self) -> Result<(), LayoutError> {
        if self.master_capacity == 0
            || self.slave_capacity == 0
            || self.master_ratio.numerator() >= self.master_ratio.denominator()
        {
            return Err(LayoutError::InvalidConfig);
        }
        Ok(())
    }
}

impl LayoutConfig {
    pub fn validate(&self) -> Result<(), LayoutError> {
        match self {
            Self::MasterStack(config) => config.validate(),
            Self::Maximized(_) | Self::Fullscreen => Ok(()),
        }
    }

    pub const fn required_bounds_scope(&self) -> BoundsScope {
        match self {
            Self::Fullscreen => BoundsScope::Screen,
            Self::MasterStack(_) | Self::Maximized(_) => BoundsScope::WorkArea,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BoundsScope {
    #[default]
    WorkArea,
    Screen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutWindow {
    pub id: WindowId,
    pub current_geometry: Rect,
    pub constraints: SizeConstraints,
    /// Logical order within the layout. Ties are resolved by WindowId.
    pub logical_order: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutRequest {
    pub layout_id: LayoutId,
    pub bounds: LayoutBounds,
    pub config: LayoutConfig,
    pub windows: Vec<LayoutWindow>,
}

impl LayoutRequest {
    pub fn validate(&self) -> Result<(), LayoutError> {
        self.bounds.validate()?;
        self.config.validate()?;
        let mut ids = BTreeSet::new();
        for window in &self.windows {
            window
                .current_geometry
                .validate()
                .map_err(|_| LayoutError::InvalidWindowGeometry)?;
            window
                .constraints
                .validate()
                .map_err(|_| LayoutError::InvalidWindowConstraints)?;
            if !ids.insert(window.id) {
                return Err(LayoutError::DuplicateWindow);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPlacement {
    pub window_id: WindowId,
    pub geometry: Rect,
    pub logical_order: u32,
    /// Lower values are behind higher values. Ties are resolved by WindowId.
    pub z_order: u32,
    pub stacking_group: Option<GroupId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackingGroupKind {
    Maximized,
    Fullscreen,
    Overflow,
}

/// A declared set of windows that intentionally share one placement geometry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackingGroup {
    pub id: GroupId,
    pub kind: StackingGroupKind,
    pub members: Vec<WindowId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LayoutResult {
    pub bounds_scope: BoundsScope,
    pub placements: Vec<WindowPlacement>,
    pub stacking_groups: Vec<StackingGroup>,
}

impl LayoutResult {
    /// Validate coverage, constraints, bounds and intentional overlap. This does not calculate a layout.
    pub fn validate_for(&self, request: &LayoutRequest) -> Result<(), LayoutError> {
        request.validate()?;
        if self.bounds_scope != request.config.required_bounds_scope() {
            return Err(LayoutError::UnexpectedBoundsScope);
        }
        let allowed_bounds = match self.bounds_scope {
            BoundsScope::WorkArea => request.bounds.work_area,
            BoundsScope::Screen => request.bounds.screen_bounds,
        };
        let expected: BTreeMap<_, _> = request.windows.iter().map(|w| (w.id, w)).collect();
        let mut actual = BTreeMap::new();

        for placement in &self.placements {
            placement
                .geometry
                .validate()
                .map_err(|_| LayoutError::InvalidPlacementGeometry)?;
            if actual.insert(placement.window_id, placement).is_some() {
                return Err(LayoutError::DuplicatePlacement);
            }
            if !contains(allowed_bounds, placement.geometry) {
                return Err(LayoutError::PlacementOutsideBounds);
            }
            let window = expected
                .get(&placement.window_id)
                .ok_or(LayoutError::UnexpectedPlacement)?;
            if placement.logical_order != window.logical_order {
                return Err(LayoutError::LogicalOrderMismatch);
            }
            if !satisfies_constraints(placement.geometry, &window.constraints) {
                return Err(LayoutError::ConstraintViolation);
            }
        }
        if actual.len() != expected.len() || expected.keys().any(|id| !actual.contains_key(id)) {
            return Err(LayoutError::IncompleteWindowCoverage);
        }

        let mut groups = BTreeMap::new();
        for group in &self.stacking_groups {
            if group.members.len() < 2 || groups.insert(group.id, group).is_some() {
                return Err(LayoutError::InvalidStackingGroup);
            }
            let mut members = BTreeSet::new();
            let mut shared_geometry = None;
            for member in &group.members {
                if !members.insert(*member) {
                    return Err(LayoutError::InvalidStackingGroup);
                }
                let placement = actual
                    .get(member)
                    .ok_or(LayoutError::InvalidStackingGroup)?;
                if placement.stacking_group != Some(group.id) {
                    return Err(LayoutError::InvalidStackingGroup);
                }
                match shared_geometry {
                    None => shared_geometry = Some(placement.geometry),
                    Some(geometry) if geometry == placement.geometry => {}
                    Some(_) => return Err(LayoutError::InvalidStackingGroup),
                }
            }
        }

        for placement in &self.placements {
            if let Some(group_id) = placement.stacking_group {
                let group = groups
                    .get(&group_id)
                    .ok_or(LayoutError::InvalidStackingGroup)?;
                if !group.members.contains(&placement.window_id) {
                    return Err(LayoutError::InvalidStackingGroup);
                }
            }
        }

        for left_index in 0..self.placements.len() {
            for right_index in (left_index + 1)..self.placements.len() {
                let left = self.placements[left_index];
                let right = self.placements[right_index];
                if overlaps(left.geometry, right.geometry) {
                    let same_declared_group = left.stacking_group.is_some()
                        && left.stacking_group == right.stacking_group
                        && left.geometry == right.geometry;
                    if !same_declared_group {
                        return Err(LayoutError::OverlappingPlacements);
                    }
                }
            }
        }

        // Stacking group semantics and exact geometry are constrained by the selected layout family.
        match &request.config {
            LayoutConfig::MasterStack(config) => {
                if groups
                    .values()
                    .any(|group| group.kind != StackingGroupKind::Overflow)
                {
                    return Err(LayoutError::InvalidStackingGroup);
                }
                let mut ordered: Vec<_> = request.windows.iter().collect();
                ordered.sort_by_key(|window| (window.logical_order, window.id));
                let master_count = ordered.len().min(config.master_capacity as usize);
                let slaves = &ordered[master_count..];
                let mut expected_by_slot: BTreeMap<usize, Vec<WindowId>> = BTreeMap::new();
                for (index, window) in slaves.iter().enumerate() {
                    expected_by_slot
                        .entry(index % config.slave_capacity as usize)
                        .or_default()
                        .push(window.id);
                }
                let expected_overflow: BTreeMap<usize, Vec<WindowId>> = expected_by_slot
                    .into_iter()
                    .filter(|(_, members)| members.len() > 1)
                    .collect();
                if groups.len() != expected_overflow.len() {
                    return Err(LayoutError::InvalidStackingGroup);
                }
                for (slot, expected_members) in expected_overflow {
                    let expected_id = GroupId(
                        u64::try_from(slot)
                            .map_err(|_| LayoutError::ArithmeticOverflow)?
                            .checked_add(1)
                            .ok_or(LayoutError::ArithmeticOverflow)?,
                    );
                    let group = groups
                        .get(&expected_id)
                        .ok_or(LayoutError::InvalidStackingGroup)?;
                    if group.kind != StackingGroupKind::Overflow
                        || group.members != expected_members
                    {
                        return Err(LayoutError::InvalidStackingGroup);
                    }
                    let primary = actual
                        .get(&expected_members[0])
                        .ok_or(LayoutError::InvalidStackingGroup)?;
                    let mut previous_overflow_z = None;
                    for overflow_id in expected_members.iter().skip(1) {
                        let overflow = actual
                            .get(overflow_id)
                            .ok_or(LayoutError::InvalidStackingGroup)?;
                        if primary.z_order <= overflow.z_order
                            || previous_overflow_z
                                .is_some_and(|previous| previous >= overflow.z_order)
                        {
                            return Err(LayoutError::InvalidStackingGroup);
                        }
                        previous_overflow_z = Some(overflow.z_order);
                    }
                }
            }
            LayoutConfig::Maximized(config) => {
                let required_geometry = inset_rect(request.bounds.work_area, config.outer_gap)?;
                if self
                    .placements
                    .iter()
                    .any(|placement| placement.geometry != required_geometry)
                {
                    return Err(LayoutError::UnexpectedPlacementGeometry);
                }
                validate_single_stacking_group(
                    &groups,
                    &expected,
                    StackingGroupKind::Maximized,
                    &self.placements,
                )?;
            }
            LayoutConfig::Fullscreen => {
                let required_geometry = request.bounds.screen_bounds;
                if self
                    .placements
                    .iter()
                    .any(|placement| placement.geometry != required_geometry)
                {
                    return Err(LayoutError::UnexpectedPlacementGeometry);
                }
                validate_single_stacking_group(
                    &groups,
                    &expected,
                    StackingGroupKind::Fullscreen,
                    &self.placements,
                )?;
            }
        }
        Ok(())
    }

    /// Returns placements in deterministic logical order, then WindowId order.
    pub fn ordered_placements(&self) -> Vec<&WindowPlacement> {
        let mut placements: Vec<_> = self.placements.iter().collect();
        placements.sort_by_key(|p| (p.logical_order, p.window_id));
        placements
    }

    /// Returns placements from back to front, then WindowId order.
    pub fn stacking_order(&self) -> Vec<&WindowPlacement> {
        let mut placements: Vec<_> = self.placements.iter().collect();
        placements.sort_by_key(|p| (p.z_order, p.window_id));
        placements
    }
}

fn validate_single_stacking_group(
    groups: &BTreeMap<GroupId, &StackingGroup>,
    expected: &BTreeMap<WindowId, &LayoutWindow>,
    required_kind: StackingGroupKind,
    placements: &[WindowPlacement],
) -> Result<(), LayoutError> {
    if expected.len() > 1 {
        if groups.len() != 1 {
            return Err(LayoutError::InvalidStackingGroup);
        }
        let group = groups
            .values()
            .next()
            .ok_or(LayoutError::InvalidStackingGroup)?;
        if group.kind != required_kind
            || group.members.len() != expected.len()
            || expected.keys().any(|id| !group.members.contains(id))
        {
            return Err(LayoutError::InvalidStackingGroup);
        }
        let mut ordered: Vec<_> = placements.iter().collect();
        ordered.sort_by_key(|placement| (placement.logical_order, placement.window_id));
        if ordered
            .windows(2)
            .any(|pair| pair[0].z_order >= pair[1].z_order)
        {
            return Err(LayoutError::InvalidStackingGroup);
        }
    } else if !groups.is_empty() {
        return Err(LayoutError::InvalidStackingGroup);
    }
    Ok(())
}

fn inset_rect(area: Rect, gap: u32) -> Result<Rect, LayoutError> {
    let twice = u64::from(gap)
        .checked_mul(2)
        .ok_or(LayoutError::ArithmeticOverflow)?;
    let width = u64::from(area.size.width)
        .checked_sub(twice)
        .ok_or(LayoutError::InsufficientGeometry)?;
    let height = u64::from(area.size.height)
        .checked_sub(twice)
        .ok_or(LayoutError::InsufficientGeometry)?;
    if width == 0 || height == 0 {
        return Err(LayoutError::InsufficientGeometry);
    }
    let x = i64::from(area.origin.x)
        .checked_add(i64::from(gap))
        .ok_or(LayoutError::ArithmeticOverflow)?;
    let y = i64::from(area.origin.y)
        .checked_add(i64::from(gap))
        .ok_or(LayoutError::ArithmeticOverflow)?;
    Rect::new(
        i32::try_from(x).map_err(|_| LayoutError::ArithmeticOverflow)?,
        i32::try_from(y).map_err(|_| LayoutError::ArithmeticOverflow)?,
        u32::try_from(width).map_err(|_| LayoutError::ArithmeticOverflow)?,
        u32::try_from(height).map_err(|_| LayoutError::ArithmeticOverflow)?,
    )
    .map_err(|_| LayoutError::InsufficientGeometry)
}

fn contains(area: Rect, candidate: Rect) -> bool {
    candidate.origin.x >= area.origin.x
        && candidate.origin.y >= area.origin.y
        && candidate.right() <= area.right()
        && candidate.bottom() <= area.bottom()
}

fn overlaps(left: Rect, right: Rect) -> bool {
    i64::from(left.origin.x) < right.right()
        && i64::from(right.origin.x) < left.right()
        && i64::from(left.origin.y) < right.bottom()
        && i64::from(right.origin.y) < left.bottom()
}

fn satisfies_constraints(geometry: Rect, constraints: &SizeConstraints) -> bool {
    let width = u64::from(geometry.size.width);
    let height = u64::from(geometry.size.height);
    if constraints
        .min
        .is_some_and(|v| width < u64::from(v.width) || height < u64::from(v.height))
    {
        return false;
    }
    if constraints
        .max
        .is_some_and(|v| width > u64::from(v.width) || height > u64::from(v.height))
    {
        return false;
    }
    if constraints
        .increments
        .is_some_and(|v| width % u64::from(v.width) != 0 || height % u64::from(v.height) != 0)
    {
        return false;
    }
    if constraints
        .min_aspect
        .is_some_and(|v| width * u64::from(v.denominator) < height * u64::from(v.numerator))
    {
        return false;
    }
    if constraints
        .max_aspect
        .is_some_and(|v| width * u64::from(v.denominator) > height * u64::from(v.numerator))
    {
        return false;
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    EmptyLayoutId,
    InvalidScreenBounds,
    InvalidWorkArea,
    WorkAreaOutsideScreen,
    InvalidConfig,
    InvalidWindowGeometry,
    InvalidWindowConstraints,
    DuplicateWindow,
    InvalidPlacementGeometry,
    DuplicatePlacement,
    UnexpectedPlacement,
    IncompleteWindowCoverage,
    PlacementOutsideBounds,
    UnexpectedBoundsScope,
    LogicalOrderMismatch,
    ConstraintViolation,
    InvalidStackingGroup,
    UnexpectedPlacementGeometry,
    OverlappingPlacements,
    ArithmeticOverflow,
    InsufficientGeometry,
    ConfigurationMismatch,
    UnsupportedLayout,
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::EmptyLayoutId => "layout identifier must not be empty",
            Self::InvalidScreenBounds => "layout screen bounds are invalid",
            Self::InvalidWorkArea => "layout work area is invalid",
            Self::WorkAreaOutsideScreen => "layout work area is outside screen bounds",
            Self::InvalidConfig => "layout configuration is invalid",
            Self::InvalidWindowGeometry => "input window geometry is invalid",
            Self::InvalidWindowConstraints => "input window constraints are invalid",
            Self::DuplicateWindow => "layout request contains a duplicate window",
            Self::InvalidPlacementGeometry => "layout result contains invalid geometry",
            Self::DuplicatePlacement => "layout result contains a duplicate placement",
            Self::UnexpectedPlacement => {
                "layout result contains a window not present in the request"
            }
            Self::IncompleteWindowCoverage => "layout result does not cover every input window",
            Self::PlacementOutsideBounds => "layout placement is outside its declared bounds",
            Self::UnexpectedBoundsScope => {
                "layout result uses bounds incompatible with its configuration"
            }
            Self::LogicalOrderMismatch => "layout result changed a window's logical order",
            Self::ConstraintViolation => "layout placement violates window size constraints",
            Self::InvalidStackingGroup => "layout result contains an invalid stacking group",
            Self::UnexpectedPlacementGeometry => {
                "layout placement does not match the required layout bounds"
            }
            Self::OverlappingPlacements => {
                "layout result contains undeclared overlapping placements"
            }
            Self::ArithmeticOverflow => "layout arithmetic overflowed",
            Self::InsufficientGeometry => "available geometry cannot satisfy the requested layout",
            Self::ConfigurationMismatch => "layout identifier and configuration do not match",
            Self::UnsupportedLayout => "layout identifier is not a built-in layout",
        };
        f.write_str(message)
    }
}
impl std::error::Error for LayoutError {}

/// Extension point for a future layout algorithm. No implementation is included.
pub trait LayoutAlgorithm: Send + Sync {
    fn id(&self) -> &LayoutId;
    fn calculate(&self, request: &LayoutRequest) -> Result<LayoutResult, LayoutError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use ktile_model::{Ratio, Size};

    fn request(config: LayoutConfig) -> LayoutRequest {
        LayoutRequest {
            layout_id: LayoutId::new("test-layout").unwrap(),
            bounds: LayoutBounds {
                screen_bounds: Rect::new(0, 0, 1200, 900).unwrap(),
                work_area: Rect::new(0, 40, 1200, 860).unwrap(),
            },
            config,
            windows: vec![
                LayoutWindow {
                    id: WindowId(1),
                    current_geometry: Rect::new(0, 40, 600, 860).unwrap(),
                    constraints: SizeConstraints::default(),
                    logical_order: 0,
                },
                LayoutWindow {
                    id: WindowId(2),
                    current_geometry: Rect::new(600, 40, 600, 860).unwrap(),
                    constraints: SizeConstraints::default(),
                    logical_order: 1,
                },
            ],
        }
    }

    fn placement(id: u64, x: i32, width: u32, order: u32, z: u32) -> WindowPlacement {
        WindowPlacement {
            window_id: WindowId(id),
            geometry: Rect::new(x, 40, width, 860).unwrap(),
            logical_order: order,
            z_order: z,
            stacking_group: None,
        }
    }

    #[test]
    fn layout_id_rejects_empty_values() {
        assert_eq!(LayoutId::new("  "), Err(LayoutError::EmptyLayoutId));
    }

    #[test]
    fn request_rejects_duplicate_window_ids() {
        let mut req = request(LayoutConfig::Maximized(MaximizedConfig::default()));
        req.windows.push(req.windows[0].clone());
        assert_eq!(req.validate(), Err(LayoutError::DuplicateWindow));
    }

    #[test]
    fn result_rejects_duplicate_placements() {
        let req = request(LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 3,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        }));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 600, 0, 0), placement(1, 600, 600, 0, 1)],
            stacking_groups: vec![],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::DuplicatePlacement)
        );
    }

    #[test]
    fn result_requires_exact_window_coverage() {
        let req = request(LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 3,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        }));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 600, 0, 0)],
            stacking_groups: vec![],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::IncompleteWindowCoverage)
        );
    }

    #[test]
    fn result_rejects_placement_outside_selected_bounds() {
        let req = request(LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 3,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        }));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 600, 0, 0), placement(2, 600, 600, 1, 1)],
            stacking_groups: vec![],
        };
        let mut outside = result;
        outside.placements[1].geometry = Rect::new(600, 40, 700, 860).unwrap();
        assert_eq!(
            outside.validate_for(&req),
            Err(LayoutError::PlacementOutsideBounds)
        );
    }

    #[test]
    fn bounds_require_work_area_inside_screen() {
        let mut req = request(LayoutConfig::Maximized(MaximizedConfig::default()));
        req.bounds.work_area = Rect::new(0, 0, 1300, 900).unwrap();
        assert_eq!(req.validate(), Err(LayoutError::WorkAreaOutsideScreen));
    }

    #[test]
    fn fullscreen_requires_screen_scope() {
        let req = request(LayoutConfig::Fullscreen);
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 600, 0, 0), placement(2, 600, 600, 1, 1)],
            stacking_groups: vec![],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::UnexpectedBoundsScope)
        );
    }

    #[test]
    fn fullscreen_allows_declared_shared_screen_geometry() {
        let req = request(LayoutConfig::Fullscreen);
        let result = LayoutResult {
            bounds_scope: BoundsScope::Screen,
            placements: vec![
                WindowPlacement {
                    window_id: WindowId(1),
                    geometry: Rect::new(0, 0, 1200, 900).unwrap(),
                    logical_order: 0,
                    z_order: 0,
                    stacking_group: Some(GroupId(8)),
                },
                WindowPlacement {
                    window_id: WindowId(2),
                    geometry: Rect::new(0, 0, 1200, 900).unwrap(),
                    logical_order: 1,
                    z_order: 1,
                    stacking_group: Some(GroupId(8)),
                },
            ],
            stacking_groups: vec![StackingGroup {
                id: GroupId(8),
                kind: StackingGroupKind::Fullscreen,
                members: vec![WindowId(1), WindowId(2)],
            }],
        };
        assert_eq!(result.validate_for(&req), Ok(()));
    }

    #[test]
    fn maximized_requires_one_matching_group_for_multiple_windows() {
        let req = request(LayoutConfig::Maximized(MaximizedConfig::default()));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 1200, 0, 0), placement(2, 0, 1200, 1, 1)],
            stacking_groups: vec![StackingGroup {
                id: GroupId(10),
                kind: StackingGroupKind::Overflow,
                members: vec![WindowId(1), WindowId(2)],
            }],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::InvalidStackingGroup)
        );
    }

    #[test]
    fn master_stack_rejects_non_overflow_stacking_group() {
        let req = request(LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 3,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        }));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![
                WindowPlacement {
                    window_id: WindowId(1),
                    geometry: Rect::new(0, 40, 1200, 860).unwrap(),
                    logical_order: 0,
                    z_order: 0,
                    stacking_group: Some(GroupId(11)),
                },
                WindowPlacement {
                    window_id: WindowId(2),
                    geometry: Rect::new(0, 40, 1200, 860).unwrap(),
                    logical_order: 1,
                    z_order: 1,
                    stacking_group: Some(GroupId(11)),
                },
            ],
            stacking_groups: vec![StackingGroup {
                id: GroupId(11),
                kind: StackingGroupKind::Maximized,
                members: vec![WindowId(1), WindowId(2)],
            }],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::InvalidStackingGroup)
        );
    }

    #[test]
    fn accidental_overlap_is_rejected() {
        let req = request(LayoutConfig::Maximized(MaximizedConfig::default()));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 700, 0, 0), placement(2, 600, 600, 1, 1)],
            stacking_groups: vec![],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::OverlappingPlacements)
        );
    }

    #[test]
    fn stacking_group_requires_shared_geometry() {
        let req = request(LayoutConfig::Maximized(MaximizedConfig::default()));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![
                WindowPlacement {
                    window_id: WindowId(1),
                    geometry: Rect::new(0, 40, 1200, 860).unwrap(),
                    logical_order: 0,
                    z_order: 0,
                    stacking_group: Some(GroupId(9)),
                },
                WindowPlacement {
                    window_id: WindowId(2),
                    geometry: Rect::new(0, 40, 1000, 860).unwrap(),
                    logical_order: 1,
                    z_order: 1,
                    stacking_group: Some(GroupId(9)),
                },
            ],
            stacking_groups: vec![StackingGroup {
                id: GroupId(9),
                kind: StackingGroupKind::Maximized,
                members: vec![WindowId(1), WindowId(2)],
            }],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::InvalidStackingGroup)
        );
    }

    #[test]
    fn placement_constraints_are_enforced() {
        let mut req = request(LayoutConfig::Maximized(MaximizedConfig::default()));
        req.windows[0].constraints.min = Some(Size::new(700, 500).unwrap());
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 600, 0, 0), placement(2, 600, 600, 1, 1)],
            stacking_groups: vec![],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::ConstraintViolation)
        );
    }

    #[test]
    fn deterministic_order_uses_window_id_as_tie_breaker() {
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(2, 600, 600, 0, 4), placement(1, 0, 600, 0, 4)],
            stacking_groups: vec![],
        };
        let logical: Vec<_> = result
            .ordered_placements()
            .iter()
            .map(|p| p.window_id)
            .collect();
        let z: Vec<_> = result
            .stacking_order()
            .iter()
            .map(|p| p.window_id)
            .collect();
        assert_eq!(logical, vec![WindowId(1), WindowId(2)]);
        assert_eq!(z, vec![WindowId(1), WindowId(2)]);
    }

    #[test]
    fn maximized_single_window_must_fill_work_area() {
        let mut req = request(LayoutConfig::Maximized(MaximizedConfig::default()));
        req.windows.truncate(1);
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 600, 0, 0)],
            stacking_groups: vec![],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::UnexpectedPlacementGeometry)
        );
    }

    #[test]
    fn fullscreen_single_window_must_fill_screen_bounds() {
        let mut req = request(LayoutConfig::Fullscreen);
        req.windows.truncate(1);
        let result = LayoutResult {
            bounds_scope: BoundsScope::Screen,
            placements: vec![placement(1, 0, 1200, 0, 0)],
            stacking_groups: vec![],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::UnexpectedPlacementGeometry)
        );
    }

    #[test]
    fn master_stack_requires_exact_overflow_membership() {
        let mut req = request(LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 1,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        }));
        req.windows.push(LayoutWindow {
            id: WindowId(3),
            current_geometry: Rect::new(0, 40, 400, 860).unwrap(),
            constraints: SizeConstraints::default(),
            logical_order: 2,
        });
        let mut first = placement(1, 600, 600, 0, 0);
        first.stacking_group = Some(GroupId(12));
        let second = placement(2, 0, 600, 1, 1);
        let mut third = placement(3, 600, 600, 2, 2);
        third.stacking_group = Some(GroupId(12));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![first, second, third],
            stacking_groups: vec![StackingGroup {
                id: GroupId(12),
                kind: StackingGroupKind::Overflow,
                members: vec![WindowId(1), WindowId(3)],
            }],
        };
        assert_eq!(
            result.validate_for(&req),
            Err(LayoutError::InvalidStackingGroup)
        );
    }

    #[test]
    fn master_stack_accepts_valid_overflow_slot_group() {
        let mut req = request(LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 1,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        }));
        req.windows.push(LayoutWindow {
            id: WindowId(3),
            current_geometry: Rect::new(600, 40, 600, 860).unwrap(),
            constraints: SizeConstraints::default(),
            logical_order: 2,
        });
        let mut overflow_slot = placement(2, 600, 600, 1, 3);
        overflow_slot.stacking_group = Some(GroupId(1));
        let mut overflow_window = placement(3, 600, 600, 2, 2);
        overflow_window.stacking_group = Some(GroupId(1));
        let result = LayoutResult {
            bounds_scope: BoundsScope::WorkArea,
            placements: vec![placement(1, 0, 600, 0, 0), overflow_slot, overflow_window],
            stacking_groups: vec![StackingGroup {
                id: GroupId(1),
                kind: StackingGroupKind::Overflow,
                members: vec![WindowId(2), WindowId(3)],
            }],
        };
        assert_eq!(result.validate_for(&req), Ok(()));
    }

    #[test]
    fn master_stack_config_retains_stale_window_proportion_preferences() {
        let config = MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 3,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::from([(WindowId(999), Ratio::new(2, 3).unwrap())]),
            slave_proportions: BTreeMap::from([(WindowId(998), Ratio::new(3, 4).unwrap())]),
            inner_gap: 8,
            outer_gap: 12,
        };
        assert!(config.validate().is_ok());
        let request = request(LayoutConfig::MasterStack(config.clone()));
        assert!(
            request.validate().is_ok(),
            "stale preference IDs must not invalidate a layout request"
        );
        assert_eq!(
            config.master_proportions[&WindowId(999)],
            Ratio::new(2, 3).unwrap()
        );
        assert_eq!(
            config.slave_proportions[&WindowId(998)],
            Ratio::new(3, 4).unwrap()
        );
    }

    #[test]
    fn master_stack_config_rejects_zero_capacity_and_unit_ratio() {
        let config = LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 0,
            slave_capacity: 3,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        });
        assert_eq!(config.validate(), Err(LayoutError::InvalidConfig));
        let config = LayoutConfig::MasterStack(MasterStackConfig {
            orientation: MasterStackOrientation::VerticalLeft,
            master_capacity: 1,
            slave_capacity: 3,
            master_ratio: Ratio::new(1, 1).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 8,
            outer_gap: 12,
        });
        assert_eq!(config.validate(), Err(LayoutError::InvalidConfig));
    }
}
