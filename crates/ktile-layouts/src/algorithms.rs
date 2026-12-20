//! Deterministic, backend-independent implementations of Ktile's six v1 layouts.

use std::collections::BTreeMap;

use ktile_model::{GroupId, Ratio, Rect, WindowId};

use crate::{
    BoundsScope, LayoutAlgorithm, LayoutConfig, LayoutError, LayoutId, LayoutRequest, LayoutResult,
    LayoutWindow, MasterStackConfig, MasterStackOrientation, MaximizedConfig, StackingGroup,
    StackingGroupKind, WindowPlacement,
};

/// One of the six built-in layouts. Instances are immutable and can be shared by the Core registry.
#[derive(Debug, Clone)]
pub struct BuiltinLayout {
    id: LayoutId,
}

impl BuiltinLayout {
    pub fn new(id: impl Into<String>) -> Result<Self, LayoutError> {
        let id = LayoutId::new(id)?;
        if !matches!(
            id.as_str(),
            "vertical-left"
                | "vertical-right"
                | "horizontal-top"
                | "horizontal-bottom"
                | "maximized"
                | "fullscreen"
        ) {
            return Err(LayoutError::UnsupportedLayout);
        }
        Ok(Self { id })
    }

    pub fn all() -> Vec<Self> {
        [
            "vertical-left",
            "vertical-right",
            "horizontal-top",
            "horizontal-bottom",
            "maximized",
            "fullscreen",
        ]
        .into_iter()
        .map(|id| Self::new(id).expect("built-in layout identifier is valid"))
        .collect()
    }
}

impl LayoutAlgorithm for BuiltinLayout {
    fn id(&self) -> &LayoutId {
        &self.id
    }

    fn calculate(&self, request: &LayoutRequest) -> Result<LayoutResult, LayoutError> {
        request.validate()?;
        match (&request.config, self.id.as_str()) {
            (LayoutConfig::MasterStack(config), id) if id == orientation_id(config.orientation) => {
                calculate_master_stack(request, config)
            }
            (LayoutConfig::Maximized(config), "maximized") => calculate_maximized(request, config),
            (LayoutConfig::Fullscreen, "fullscreen") => calculate_fullscreen(request),
            _ => Err(LayoutError::ConfigurationMismatch),
        }
    }
}

fn orientation_id(orientation: MasterStackOrientation) -> &'static str {
    match orientation {
        MasterStackOrientation::VerticalLeft => "vertical-left",
        MasterStackOrientation::VerticalRight => "vertical-right",
        MasterStackOrientation::HorizontalTop => "horizontal-top",
        MasterStackOrientation::HorizontalBottom => "horizontal-bottom",
    }
}

fn calculate_master_stack(
    request: &LayoutRequest,
    config: &MasterStackConfig,
) -> Result<LayoutResult, LayoutError> {
    let mut ordered = request.windows.clone();
    ordered.sort_by_key(|window| (window.logical_order, window.id));

    let mut result = LayoutResult {
        bounds_scope: BoundsScope::WorkArea,
        placements: Vec::with_capacity(ordered.len()),
        stacking_groups: Vec::new(),
    };
    if ordered.is_empty() {
        return Ok(result);
    }
    let area = inset(request.bounds.work_area, config.outer_gap)?;

    let master_count = ordered.len().min(config.master_capacity as usize);
    let slaves = &ordered[master_count..];
    if slaves.is_empty() {
        let master_slots = allocate_slots(
            area,
            &ordered,
            &config.master_proportions,
            config.inner_gap,
            is_vertical(config.orientation),
        )?;
        for (window, geometry) in ordered.iter().zip(master_slots) {
            result
                .placements
                .push(placement(window, geometry, rank(window, &ordered)?, None));
        }
        result.validate_for(request)?;
        return Ok(result);
    }

    let (master_area, slave_area) = split_regions(area, config)?;
    let master_windows = &ordered[..master_count];
    let master_slots = allocate_slots(
        master_area,
        master_windows,
        &config.master_proportions,
        config.inner_gap,
        is_vertical(config.orientation),
    )?;
    for (window, geometry) in master_windows.iter().zip(master_slots) {
        result
            .placements
            .push(placement(window, geometry, rank(window, &ordered)?, None));
    }

    let visible_slave_count = slaves.len().min(config.slave_capacity as usize);
    let visible_slaves = &slaves[..visible_slave_count];
    let slave_slots = allocate_slots(
        slave_area,
        visible_slaves,
        &config.slave_proportions,
        config.inner_gap,
        is_vertical(config.orientation),
    )?;

    let mut group_members: BTreeMap<usize, Vec<&LayoutWindow>> = BTreeMap::new();
    for (index, window) in slaves.iter().enumerate() {
        let slot = index % config.slave_capacity as usize;
        group_members.entry(slot).or_default().push(window);
    }

    for (slot, members) in group_members {
        let geometry = slave_slots[slot];
        let primary = members[0];
        let overflow = members.len() > 1;
        let group_id = if overflow {
            Some(GroupId(
                u64::try_from(slot)
                    .map_err(|_| LayoutError::ArithmeticOverflow)?
                    .checked_add(1)
                    .ok_or(LayoutError::ArithmeticOverflow)?,
            ))
        } else {
            None
        };
        for member in &members {
            let mut z = rank(member, &ordered)?;
            if *member == primary && overflow {
                z = u32::try_from(ordered.len())
                    .map_err(|_| LayoutError::ArithmeticOverflow)?
                    .checked_add(z)
                    .ok_or(LayoutError::ArithmeticOverflow)?;
            }
            result
                .placements
                .push(placement(member, geometry, z, group_id));
        }
        if let Some(id) = group_id {
            result.stacking_groups.push(StackingGroup {
                id,
                kind: StackingGroupKind::Overflow,
                members: members.iter().map(|window| window.id).collect(),
            });
        }
    }

    result.placements.sort_by_key(|item| item.window_id);
    result.stacking_groups.sort_by_key(|group| group.id);
    result.validate_for(request)?;
    Ok(result)
}

fn calculate_maximized(
    request: &LayoutRequest,
    config: &MaximizedConfig,
) -> Result<LayoutResult, LayoutError> {
    let mut windows = request.windows.clone();
    windows.sort_by_key(|window| (window.logical_order, window.id));
    let mut result = LayoutResult {
        bounds_scope: BoundsScope::WorkArea,
        placements: Vec::with_capacity(windows.len()),
        stacking_groups: Vec::new(),
    };
    if windows.is_empty() {
        return Ok(result);
    }
    let geometry = inset(request.bounds.work_area, config.outer_gap)?;
    let group_id = if windows.len() > 1 {
        Some(GroupId(1))
    } else {
        None
    };
    for (index, window) in windows.iter().enumerate() {
        result.placements.push(placement(
            window,
            geometry,
            u32::try_from(index).map_err(|_| LayoutError::ArithmeticOverflow)?,
            group_id,
        ));
    }
    if let Some(id) = group_id {
        result.stacking_groups.push(StackingGroup {
            id,
            kind: StackingGroupKind::Maximized,
            members: windows.iter().map(|window| window.id).collect(),
        });
    }
    result.validate_for(request)?;
    Ok(result)
}

fn calculate_fullscreen(request: &LayoutRequest) -> Result<LayoutResult, LayoutError> {
    let geometry = request.bounds.screen_bounds;
    let mut windows = request.windows.clone();
    windows.sort_by_key(|window| (window.logical_order, window.id));
    let mut result = LayoutResult {
        bounds_scope: BoundsScope::Screen,
        placements: Vec::with_capacity(windows.len()),
        stacking_groups: Vec::new(),
    };
    let group_id = if windows.len() > 1 {
        Some(GroupId(1))
    } else {
        None
    };
    for (index, window) in windows.iter().enumerate() {
        result.placements.push(placement(
            window,
            geometry,
            u32::try_from(index).map_err(|_| LayoutError::ArithmeticOverflow)?,
            group_id,
        ));
    }
    if let Some(id) = group_id {
        result.stacking_groups.push(StackingGroup {
            id,
            kind: StackingGroupKind::Fullscreen,
            members: windows.iter().map(|window| window.id).collect(),
        });
    }
    result.validate_for(request)?;
    Ok(result)
}

fn placement(
    window: &LayoutWindow,
    geometry: Rect,
    z_order: u32,
    stacking_group: Option<GroupId>,
) -> WindowPlacement {
    WindowPlacement {
        window_id: window.id,
        geometry,
        logical_order: window.logical_order,
        z_order,
        stacking_group,
    }
}

fn rank(window: &LayoutWindow, ordered: &[LayoutWindow]) -> Result<u32, LayoutError> {
    let index = ordered
        .iter()
        .position(|candidate| candidate.id == window.id)
        .ok_or(LayoutError::UnexpectedPlacement)?;
    u32::try_from(index).map_err(|_| LayoutError::ArithmeticOverflow)
}

fn is_vertical(orientation: MasterStackOrientation) -> bool {
    matches!(
        orientation,
        MasterStackOrientation::VerticalLeft | MasterStackOrientation::VerticalRight
    )
}

fn inset(area: Rect, gap: u32) -> Result<Rect, LayoutError> {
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

fn split_regions(area: Rect, config: &MasterStackConfig) -> Result<(Rect, Rect), LayoutError> {
    let vertical = is_vertical(config.orientation);
    let total = if vertical {
        area.size.width
    } else {
        area.size.height
    };
    let usable = total
        .checked_sub(config.inner_gap)
        .ok_or(LayoutError::InsufficientGeometry)?;
    let master = u64::from(usable)
        .checked_mul(u64::from(config.master_ratio.numerator()))
        .ok_or(LayoutError::ArithmeticOverflow)?
        / u64::from(config.master_ratio.denominator());
    let master = u32::try_from(master).map_err(|_| LayoutError::ArithmeticOverflow)?;
    let slave = usable
        .checked_sub(master)
        .ok_or(LayoutError::InsufficientGeometry)?;
    if master == 0 || slave == 0 {
        return Err(LayoutError::InsufficientGeometry);
    }
    let gap = i64::from(config.inner_gap);
    let (master_x, master_y, master_w, master_h, slave_x, slave_y, slave_w, slave_h) =
        match config.orientation {
            MasterStackOrientation::VerticalLeft => (
                i64::from(area.origin.x),
                i64::from(area.origin.y),
                master,
                area.size.height,
                i64::from(area.origin.x) + i64::from(master) + gap,
                i64::from(area.origin.y),
                slave,
                area.size.height,
            ),
            MasterStackOrientation::VerticalRight => (
                i64::from(area.origin.x) + i64::from(slave) + gap,
                i64::from(area.origin.y),
                master,
                area.size.height,
                i64::from(area.origin.x),
                i64::from(area.origin.y),
                slave,
                area.size.height,
            ),
            MasterStackOrientation::HorizontalTop => (
                i64::from(area.origin.x),
                i64::from(area.origin.y),
                area.size.width,
                master,
                i64::from(area.origin.x),
                i64::from(area.origin.y) + i64::from(master) + gap,
                area.size.width,
                slave,
            ),
            MasterStackOrientation::HorizontalBottom => (
                i64::from(area.origin.x),
                i64::from(area.origin.y) + i64::from(slave) + gap,
                area.size.width,
                master,
                i64::from(area.origin.x),
                i64::from(area.origin.y),
                area.size.width,
                slave,
            ),
        };
    Ok((
        checked_rect(master_x, master_y, master_w, master_h)?,
        checked_rect(slave_x, slave_y, slave_w, slave_h)?,
    ))
}

fn allocate_slots(
    area: Rect,
    windows: &[LayoutWindow],
    proportions: &BTreeMap<WindowId, Ratio>,
    gap: u32,
    vertical: bool,
) -> Result<Vec<Rect>, LayoutError> {
    if windows.is_empty() {
        return Ok(Vec::new());
    }
    let count = u32::try_from(windows.len()).map_err(|_| LayoutError::ArithmeticOverflow)?;
    let total = if vertical {
        area.size.height
    } else {
        area.size.width
    };
    let gaps = gap
        .checked_mul(count.saturating_sub(1))
        .ok_or(LayoutError::ArithmeticOverflow)?;
    let available = total
        .checked_sub(gaps)
        .ok_or(LayoutError::InsufficientGeometry)?;
    if available < count {
        return Err(LayoutError::InsufficientGeometry);
    }
    let weights: Vec<Ratio> = windows
        .iter()
        .map(|window| {
            proportions
                .get(&window.id)
                .copied()
                .unwrap_or(Ratio::new(1, 1).expect("unit ratio"))
        })
        .collect();
    let lengths = weighted_lengths(available, &weights)?;
    let mut offset = 0u32;
    let mut slots = Vec::with_capacity(windows.len());
    for length in lengths {
        let geometry = if vertical {
            checked_rect(
                i64::from(area.origin.x),
                i64::from(area.origin.y) + i64::from(offset),
                area.size.width,
                length,
            )?
        } else {
            checked_rect(
                i64::from(area.origin.x) + i64::from(offset),
                i64::from(area.origin.y),
                length,
                area.size.height,
            )?
        };
        slots.push(geometry);
        offset = offset
            .checked_add(length)
            .ok_or(LayoutError::ArithmeticOverflow)?;
        if slots.len() < windows.len() {
            offset = offset
                .checked_add(gap)
                .ok_or(LayoutError::ArithmeticOverflow)?;
        }
    }
    Ok(slots)
}

fn weighted_lengths(total: u32, weights: &[Ratio]) -> Result<Vec<u32>, LayoutError> {
    if weights.is_empty() {
        return Ok(Vec::new());
    }
    let count = u32::try_from(weights.len()).map_err(|_| LayoutError::ArithmeticOverflow)?;
    let distributable = total
        .checked_sub(count)
        .ok_or(LayoutError::InsufficientGeometry)?;

    let mut common_denominator = 1u128;
    for weight in weights {
        let denominator = u128::from(weight.denominator());
        let divisor = gcd(common_denominator, denominator);
        common_denominator = common_denominator
            .checked_div(divisor)
            .and_then(|value| value.checked_mul(denominator))
            .ok_or(LayoutError::ArithmeticOverflow)?;
    }

    let mut numerators = Vec::with_capacity(weights.len());
    let mut sum = 0u128;
    for weight in weights {
        let scaled = u128::from(weight.numerator())
            .checked_mul(common_denominator / u128::from(weight.denominator()))
            .ok_or(LayoutError::ArithmeticOverflow)?;
        sum = sum
            .checked_add(scaled)
            .ok_or(LayoutError::ArithmeticOverflow)?;
        numerators.push(scaled);
    }

    let mut lengths = Vec::with_capacity(weights.len());
    let mut allocated = 0u32;
    for numerator in &numerators {
        let pixels = u128::from(distributable)
            .checked_mul(*numerator)
            .ok_or(LayoutError::ArithmeticOverflow)?
            / sum;
        let pixels = u32::try_from(pixels).map_err(|_| LayoutError::ArithmeticOverflow)?;
        allocated = allocated
            .checked_add(pixels)
            .ok_or(LayoutError::ArithmeticOverflow)?;
        lengths.push(
            pixels
                .checked_add(1)
                .ok_or(LayoutError::ArithmeticOverflow)?,
        );
    }

    // Deterministic remainder policy: distribute leftover pixels in stable input order.
    let mut remainder = distributable
        .checked_sub(allocated)
        .ok_or(LayoutError::ArithmeticOverflow)?;
    for length in &mut lengths {
        if remainder == 0 {
            break;
        }
        *length = length
            .checked_add(1)
            .ok_or(LayoutError::ArithmeticOverflow)?;
        remainder -= 1;
    }
    if remainder != 0 {
        return Err(LayoutError::ArithmeticOverflow);
    }
    Ok(lengths)
}

fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

fn checked_rect(x: i64, y: i64, width: u32, height: u32) -> Result<Rect, LayoutError> {
    Rect::new(
        i32::try_from(x).map_err(|_| LayoutError::ArithmeticOverflow)?,
        i32::try_from(y).map_err(|_| LayoutError::ArithmeticOverflow)?,
        width,
        height,
    )
    .map_err(|_| LayoutError::InsufficientGeometry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LayoutBounds, LayoutWindow};
    use ktile_model::SizeConstraints;

    fn request(id: &str, config: LayoutConfig, count: u64) -> LayoutRequest {
        LayoutRequest {
            layout_id: LayoutId::new(id).unwrap(),
            bounds: LayoutBounds {
                screen_bounds: Rect::new(0, 0, 1200, 900).unwrap(),
                work_area: Rect::new(0, 40, 1200, 860).unwrap(),
            },
            config,
            windows: (1..=count)
                .map(|id| LayoutWindow {
                    id: WindowId(id),
                    current_geometry: Rect::new(0, 40, 100, 100).unwrap(),
                    constraints: SizeConstraints::default(),
                    logical_order: u32::try_from(id - 1).unwrap(),
                })
                .collect(),
        }
    }

    fn master(orientation: MasterStackOrientation) -> LayoutConfig {
        LayoutConfig::MasterStack(MasterStackConfig {
            orientation,
            master_capacity: 1,
            slave_capacity: 2,
            master_ratio: Ratio::new(1, 2).unwrap(),
            master_proportions: BTreeMap::new(),
            slave_proportions: BTreeMap::new(),
            inner_gap: 10,
            outer_gap: 0,
        })
    }

    #[test]
    fn all_directional_orientations_produce_valid_results() {
        for (id, orientation) in [
            ("vertical-left", MasterStackOrientation::VerticalLeft),
            ("vertical-right", MasterStackOrientation::VerticalRight),
            ("horizontal-top", MasterStackOrientation::HorizontalTop),
            (
                "horizontal-bottom",
                MasterStackOrientation::HorizontalBottom,
            ),
        ] {
            let req = request(id, master(orientation), 4);
            let result = BuiltinLayout::new(id).unwrap().calculate(&req).unwrap();
            assert_eq!(result.validate_for(&req), Ok(()));
            assert_eq!(result.placements.len(), 4);

            let geometry = |id| {
                result
                    .placements
                    .iter()
                    .find(|placement| placement.window_id == WindowId(id))
                    .unwrap()
                    .geometry
            };
            let expected = match orientation {
                MasterStackOrientation::VerticalLeft => [
                    Rect::new(0, 40, 595, 860).unwrap(),
                    Rect::new(605, 40, 595, 425).unwrap(),
                    Rect::new(605, 475, 595, 425).unwrap(),
                    Rect::new(605, 40, 595, 425).unwrap(),
                ],
                MasterStackOrientation::VerticalRight => [
                    Rect::new(605, 40, 595, 860).unwrap(),
                    Rect::new(0, 40, 595, 425).unwrap(),
                    Rect::new(0, 475, 595, 425).unwrap(),
                    Rect::new(0, 40, 595, 425).unwrap(),
                ],
                MasterStackOrientation::HorizontalTop => [
                    Rect::new(0, 40, 1200, 425).unwrap(),
                    Rect::new(0, 475, 595, 425).unwrap(),
                    Rect::new(605, 475, 595, 425).unwrap(),
                    Rect::new(0, 475, 595, 425).unwrap(),
                ],
                MasterStackOrientation::HorizontalBottom => [
                    Rect::new(0, 475, 1200, 425).unwrap(),
                    Rect::new(0, 40, 595, 425).unwrap(),
                    Rect::new(605, 40, 595, 425).unwrap(),
                    Rect::new(0, 40, 595, 425).unwrap(),
                ],
            };
            for (window_id, expected_geometry) in (1..=4).zip(expected) {
                assert_eq!(
                    geometry(window_id),
                    expected_geometry,
                    "unexpected placement for window {window_id} in {orientation:?}"
                );
            }
        }
    }

    #[test]
    fn overflow_is_cyclic_and_grouped_per_slot_with_primary_in_front() {
        let req = request(
            "vertical-left",
            master(MasterStackOrientation::VerticalLeft),
            6,
        );
        let result = BuiltinLayout::new("vertical-left")
            .unwrap()
            .calculate(&req)
            .unwrap();
        assert_eq!(result.stacking_groups.len(), 2);
        for group in &result.stacking_groups {
            assert!(group.members.len() >= 2);
            let primary = group.members[0];
            let primary_z = result
                .placements
                .iter()
                .find(|p| p.window_id == primary)
                .unwrap()
                .z_order;
            for member in group.members.iter().skip(1) {
                let member_z = result
                    .placements
                    .iter()
                    .find(|p| p.window_id == *member)
                    .unwrap()
                    .z_order;
                assert!(primary_z > member_z);
            }
        }
    }

    #[test]
    fn maximized_insets_work_area_and_fullscreen_uses_screen_bounds() {
        let max = request(
            "maximized",
            LayoutConfig::Maximized(MaximizedConfig { outer_gap: 5 }),
            2,
        );
        let max_result = BuiltinLayout::new("maximized")
            .unwrap()
            .calculate(&max)
            .unwrap();
        assert!(
            max_result
                .placements
                .iter()
                .all(|p| p.geometry == Rect::new(5, 45, 1190, 850).unwrap())
        );

        let full = request("fullscreen", LayoutConfig::Fullscreen, 2);
        let full_result = BuiltinLayout::new("fullscreen")
            .unwrap()
            .calculate(&full)
            .unwrap();
        assert!(
            full_result
                .placements
                .iter()
                .all(|p| p.geometry == Rect::new(0, 0, 1200, 900).unwrap())
        );
    }

    #[test]
    fn one_window_uses_full_inset_area_without_creating_a_slave_region() {
        for (id, orientation) in [
            ("vertical-left", MasterStackOrientation::VerticalLeft),
            ("vertical-right", MasterStackOrientation::VerticalRight),
            ("horizontal-top", MasterStackOrientation::HorizontalTop),
            (
                "horizontal-bottom",
                MasterStackOrientation::HorizontalBottom,
            ),
        ] {
            let mut config = master(orientation);
            let LayoutConfig::MasterStack(ref mut options) = config else {
                unreachable!()
            };
            options.master_capacity = 4;
            options.outer_gap = 5;
            let req = request(id, config, 1);
            let result = BuiltinLayout::new(id).unwrap().calculate(&req).unwrap();
            assert_eq!(
                result.placements[0].geometry,
                Rect::new(5, 45, 1190, 850).unwrap()
            );
            assert!(result.stacking_groups.is_empty());
        }
    }

    #[test]
    fn master_and_slave_weights_are_independent_and_keyed_by_window_id() {
        let mut config = master(MasterStackOrientation::VerticalLeft);
        let LayoutConfig::MasterStack(ref mut options) = config else {
            unreachable!()
        };
        options.master_capacity = 2;
        options.slave_capacity = 2;
        options.master_proportions = BTreeMap::from([
            (WindowId(1), Ratio::new(1, 3).unwrap()),
            (WindowId(2), Ratio::new(2, 3).unwrap()),
        ]);
        options.slave_proportions = BTreeMap::from([
            (WindowId(3), Ratio::new(1, 3).unwrap()),
            (WindowId(4), Ratio::new(2, 3).unwrap()),
        ]);
        let req = request("vertical-left", config, 4);
        let result = BuiltinLayout::new("vertical-left")
            .unwrap()
            .calculate(&req)
            .unwrap();
        let geometry = |id| {
            result
                .placements
                .iter()
                .find(|placement| placement.window_id == WindowId(id))
                .unwrap()
                .geometry
        };
        assert_eq!(geometry(1), Rect::new(0, 40, 595, 284).unwrap());
        assert_eq!(geometry(2), Rect::new(0, 334, 595, 566).unwrap());
        assert_eq!(geometry(3), Rect::new(605, 40, 595, 284).unwrap());
        assert_eq!(geometry(4), Rect::new(605, 334, 595, 566).unwrap());
        assert!(result.stacking_groups.is_empty());
    }

    #[test]
    fn slave_capacity_one_groups_all_overflow_in_the_single_visible_slot() {
        let mut config = master(MasterStackOrientation::VerticalLeft);
        let LayoutConfig::MasterStack(ref mut options) = config else {
            unreachable!()
        };
        options.slave_capacity = 1;
        let req = request("vertical-left", config, 5);
        let result = BuiltinLayout::new("vertical-left")
            .unwrap()
            .calculate(&req)
            .unwrap();
        assert_eq!(result.stacking_groups.len(), 1);
        let group = &result.stacking_groups[0];
        assert_eq!(group.id, GroupId(1));
        assert_eq!(
            group.members,
            vec![WindowId(2), WindowId(3), WindowId(4), WindowId(5)]
        );
        let placements: Vec<_> = group
            .members
            .iter()
            .map(|id| {
                result
                    .placements
                    .iter()
                    .find(|placement| placement.window_id == *id)
                    .unwrap()
            })
            .collect();
        assert!(
            placements
                .iter()
                .all(|placement| { placement.geometry == placements[0].geometry })
        );
        assert!(placements[0].z_order > placements[1].z_order);
        assert!(placements[1].z_order < placements[2].z_order);
        assert!(placements[2].z_order < placements[3].z_order);
    }

    #[test]
    fn per_window_weights_follow_window_ids_after_reordering() {
        let mut config = master(MasterStackOrientation::VerticalLeft);
        let LayoutConfig::MasterStack(ref mut options) = config else {
            unreachable!()
        };
        options.slave_proportions = BTreeMap::from([
            (WindowId(2), Ratio::new(1, 3).unwrap()),
            (WindowId(3), Ratio::new(2, 3).unwrap()),
        ]);
        let mut req = request("vertical-left", config, 3);
        req.windows[1].logical_order = 2;
        req.windows[2].logical_order = 1;

        let result = BuiltinLayout::new("vertical-left")
            .unwrap()
            .calculate(&req)
            .unwrap();
        let geometry = |id| {
            result
                .placements
                .iter()
                .find(|placement| placement.window_id == WindowId(id))
                .unwrap()
                .geometry
        };
        assert_eq!(geometry(3), Rect::new(605, 40, 595, 567).unwrap());
        assert_eq!(geometry(2), Rect::new(605, 617, 595, 283).unwrap());
    }

    #[test]
    fn directional_outer_gap_is_applied_once_around_work_area() {
        let mut config = master(MasterStackOrientation::VerticalLeft);
        let LayoutConfig::MasterStack(ref mut options) = config else {
            unreachable!()
        };
        options.outer_gap = 5;
        let req = request("vertical-left", config, 2);
        let result = BuiltinLayout::new("vertical-left")
            .unwrap()
            .calculate(&req)
            .unwrap();
        let master_geometry = result
            .placements
            .iter()
            .find(|placement| placement.window_id == WindowId(1))
            .unwrap()
            .geometry;
        assert_eq!(master_geometry, Rect::new(5, 45, 590, 850).unwrap());
    }

    #[test]
    fn weighted_allocation_is_exact_and_deterministic() {
        let values = [Ratio::new(1, 3).unwrap(), Ratio::new(2, 3).unwrap()];
        assert_eq!(weighted_lengths(101, &values).unwrap(), vec![34, 67]);
        assert_eq!(
            weighted_lengths(
                2,
                &[Ratio::new(1, 100).unwrap(), Ratio::new(99, 100).unwrap()]
            )
            .unwrap(),
            vec![1, 1]
        );
        assert_eq!(
            weighted_lengths(1, &values),
            Err(LayoutError::InsufficientGeometry)
        );
        assert_eq!(
            weighted_lengths(101, &values).unwrap(),
            weighted_lengths(101, &values).unwrap()
        );
    }

    #[test]
    fn impossible_outer_gap_returns_an_explicit_error() {
        let req = request(
            "maximized",
            LayoutConfig::Maximized(MaximizedConfig { outer_gap: 500 }),
            1,
        );
        assert_eq!(
            BuiltinLayout::new("maximized").unwrap().calculate(&req),
            Err(LayoutError::InsufficientGeometry)
        );
    }

    #[test]
    fn empty_input_is_a_valid_empty_result() {
        let req = request("fullscreen", LayoutConfig::Fullscreen, 0);
        let result = BuiltinLayout::new("fullscreen")
            .unwrap()
            .calculate(&req)
            .unwrap();
        assert!(result.placements.is_empty());
        assert!(result.stacking_groups.is_empty());
    }
}
