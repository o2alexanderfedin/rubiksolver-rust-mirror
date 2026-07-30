use super::*;

pub(crate) const RED: u32 = 0;

pub(crate) const GREEN: u32 = 1;

pub(crate) const BLUE: u32 = 2;

pub(crate) const ORANGE: u32 = 3;

pub(crate) const YELLOW: u32 = 4;

pub(crate) const WHITE: u32 = 5;

pub(crate) type Color = u32;

pub(crate) static top: [u32; 6] = [GREEN, BLUE, RED, WHITE, ORANGE, YELLOW];

pub(crate) static color_code: [i8; 6] = [
    'R' as i32 as i8,
    'G' as i32 as i8,
    'B' as i32 as i8,
    'O' as i32 as i8,
    'Y' as i32 as i8,
    'W' as i32 as i8,
];

pub(crate) const CW: u32 = 0;

pub(crate) const CCW: u32 = 1;

pub(crate) type Rotation = u32;

pub(crate) type CubeT = *mut *mut Color;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcubeStruct {
    pub(crate) cube: CubeT,
    pub(crate) entropy: i32,
    pub(crate) hash: i32,
}

pub(crate) type EcubeT = *mut EcubeStruct;
