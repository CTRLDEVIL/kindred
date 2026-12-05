use crate::ping::{PING_PICK_RADIUS_SCREEN_HEIGHT_FRACTION, PING_POINT_AHEAD_METRES};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PingCandidate<Id> {
    pub id: Id,
    pub position: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickedTarget<Id> {
    pub point: [f32; 3],
    pub target: Option<Id>,
}

pub fn point_ahead(player: [f32; 3], ground_forward: [f32; 2]) -> [f32; 3] {
    [
        player[0] + ground_forward[0] * PING_POINT_AHEAD_METRES,
        player[1],
        player[2] + ground_forward[1] * PING_POINT_AHEAD_METRES,
    ]
}

pub fn pick_ping_target<Id: Copy>(
    candidates: &[PingCandidate<Id>],
    screen: [f32; 2],
    on_screen_at: impl Fn([f32; 3]) -> Option<[f32; 2]>,
    player: [f32; 3],
    ground_forward: [f32; 2],
) -> PickedTarget<Id> {
    let centre = [screen[0] * 0.5, screen[1] * 0.5];
    let radius = screen[1] * PING_PICK_RADIUS_SCREEN_HEIGHT_FRACTION;
    let nearest = candidates
        .iter()
        .filter_map(|candidate| {
            let at = on_screen_at(candidate.position)?;
            let away = (at[0] - centre[0]).hypot(at[1] - centre[1]);
            (away.is_finite() && away <= radius).then_some((away, candidate))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    match nearest {
        Some((_, candidate)) => PickedTarget {
            point: candidate.position,
            target: Some(candidate.id),
        },
        None => PickedTarget {
            point: point_ahead(player, ground_forward),
            target: None,
        },
    }
}
