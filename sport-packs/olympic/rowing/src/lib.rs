#![no_std]
pub enum RowingEventKind {
    Catch,
    Drive,
    Finish,
    Recovery,
}
pub enum RowingSegmentKind {
    Piece,
    Rest,
}
