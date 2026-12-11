//! Pure client-pixel projection and PTT transition logic. No OS calls.
use crate::grid::Point;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientRect {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

impl ClientRect {
    pub fn project(self, target: Point) -> Option<(i32, i32)> {
        if self.width == 0 || self.height == 0
            || !(0.0..1.0).contains(&target.x) || !(0.0..1.0).contains(&target.y) {
            return None;
        }
        let x = i64::from(self.left) + (target.x * f64::from(self.width)).floor() as i64;
        let y = i64::from(self.top) + (target.y * f64::from(self.height)).floor() as i64;
        Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PttEvent { Idle, Begin, End, Cancel }

#[derive(Default)]
pub struct PttGate { armed: bool, active: bool }

impl PttGate {
    /// Require a release after focus gain. A focus loss cancels, never finalizes.
    pub fn update(&mut self, eligible: bool, down: bool) -> PttEvent {
        if !eligible {
            self.armed = false;
            return if std::mem::take(&mut self.active) { PttEvent::Cancel } else { PttEvent::Idle };
        }
        if !down {
            self.armed = true;
            return if std::mem::take(&mut self.active) { PttEvent::End } else { PttEvent::Idle };
        }
        if self.armed && !self.active {
            self.active = true;
            return PttEvent::Begin;
        }
        PttEvent::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_monitor_origin_and_nested_coordinates() {
        let rect = ClientRect { left: -1920, top: 100, width: 1920, height: 1080 };
        assert_eq!(rect.project(crate::grid::center(3, &[5]).unwrap()), Some((-960, 640)));
        assert_eq!(rect.project(Point { x: 1.0, y: 0.5 }), None);
        assert_eq!(rect.project(Point { x: f64::NAN, y: 0.5 }), None);
        assert_eq!(ClientRect { width: 0, ..rect }.project(Point { x: 0.5, y: 0.5 }), None);
        assert_eq!(ClientRect { left: i32::MAX, ..rect }.project(Point { x: 0.5, y: 0.5 }), None);
    }
    #[test]
    fn held_key_after_focus_loss_cannot_restart_capture() {
        let mut p = PttGate::default();
        assert_eq!(p.update(true, true), PttEvent::Idle);
        assert_eq!(p.update(true, false), PttEvent::Idle);
        assert_eq!(p.update(true, true), PttEvent::Begin);
        assert_eq!(p.update(true, true), PttEvent::Idle);
        assert_eq!(p.update(false, true), PttEvent::Cancel);
        assert_eq!(p.update(true, true), PttEvent::Idle);
        assert_eq!(p.update(true, false), PttEvent::Idle);
        assert_eq!(p.update(true, true), PttEvent::Begin);
        assert_eq!(p.update(true, false), PttEvent::End);
    }
}
