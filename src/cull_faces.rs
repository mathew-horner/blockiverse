/// A bitmap where set bits represent which faces should be culled from the
/// cube.
pub type CullFaces = u8;

pub const FRONT: CullFaces = 0b00000001;
pub const BACK: CullFaces = 0b00000010;
pub const LEFT: CullFaces = 0b00000100;
pub const RIGHT: CullFaces = 0b00001000;
pub const TOP: CullFaces = 0b00010000;
pub const BOTTOM: CullFaces = 0b00100000;

pub const ALL: CullFaces = FRONT | BACK | LEFT | RIGHT | TOP | BOTTOM;
pub const NONE: CullFaces = 0;
