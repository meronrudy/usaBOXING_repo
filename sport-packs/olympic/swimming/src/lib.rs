#![no_std]
pub enum SwimmingEventKind {
    Stroke,
    Turn,
    PushOff,
}
pub enum SwimmingSegmentKind {
    Lap,
    Set,
    Rest,
}
