use super::*;
use crate::rubik_model_h::{
    color_code, top, Color, CubeT, EcubeStruct, EcubeT, Rotation, BLUE, CW, GREEN, ORANGE, RED,
    WHITE, YELLOW,
};

pub(crate) extern "C" fn populate_initial() -> CubeT {
    let cube: CubeT =
        unsafe { malloc((core::mem::size_of::<*mut Color>() as u64).wrapping_mul(6 as u64)) }
            as *mut *mut Color;
    {
        let mut face: Color = RED;
        '__b21: loop {
            if !(face <= WHITE) {
                break '__b21;
            }
            '__c21: loop {
                unsafe {
                    *cube.add(face as usize) = unsafe {
                        malloc((core::mem::size_of::<Color>() as u64).wrapping_mul(8 as u64))
                    } as *mut Color
                };
                {
                    let mut pos: i32 = 0;
                    '__b22: loop {
                        if !(pos < 8) {
                            break '__b22;
                        }
                        '__c22: loop {
                            unsafe {
                                *unsafe { (*cube.add(face as usize)).offset(pos as isize) } = face
                            };
                            break '__c22;
                        }
                        {
                            let __p = &mut pos;
                            let __t = *__p;
                            *__p += 1;
                            __t
                        };
                    }
                }
                break '__c21;
            }
            {
                let __p = &mut face;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    return cube;
}

pub(crate) extern "C" fn populate_specific(data: *const [u32; 8]) -> CubeT {
    let cube: CubeT =
        unsafe { malloc((core::mem::size_of::<*mut Color>() as u64).wrapping_mul(6 as u64)) }
            as *mut *mut Color;
    {
        let mut face: Color = RED;
        '__b23: loop {
            if !(face <= WHITE) {
                break '__b23;
            }
            '__c23: loop {
                unsafe {
                    *cube.add(face as usize) = unsafe {
                        malloc((core::mem::size_of::<Color>() as u64).wrapping_mul(8 as u64))
                    } as *mut Color
                };
                {
                    let mut pos: i32 = 0;
                    '__b24: loop {
                        if !(pos < 8) {
                            break '__b24;
                        }
                        '__c24: loop {
                            unsafe {
                                *unsafe { (*cube.add(face as usize)).offset(pos as isize) } =
                                    unsafe { (*data.add(face as usize))[pos as usize] }
                            };
                            break '__c24;
                        }
                        {
                            let __p = &mut pos;
                            let __t = *__p;
                            *__p += 1;
                            __t
                        };
                    }
                }
                break '__c23;
            }
            {
                let __p = &mut face;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    return cube;
}

pub(crate) extern "C" fn cube_hash(cube: CubeT) -> u32 {
    let mut hash: u32 = 0 as u32;
    {
        let mut face: Color = RED;
        '__b25: loop {
            if !(face <= WHITE) {
                break '__b25;
            }
            '__c25: loop {
                {
                    let mut pos: i32 = 0;
                    '__b26: loop {
                        if !(pos < 4) {
                            break '__b26;
                        }
                        '__c26: loop {
                            if unsafe {
                                *unsafe { (*cube.add(face as usize)).offset((2 * pos) as isize) }
                            } != face
                                || unsafe {
                                    *unsafe {
                                        (*cube.add(face as usize)).offset((2 * pos + 1) as isize)
                                    }
                                } != face
                            {
                                {
                                    let __p = &mut hash;
                                    let __t = *__p;
                                    *__p = (*__p).wrapping_add(1);
                                    __t
                                };
                            }
                            hash = hash << 1;
                            break '__c26;
                        }
                        {
                            let __p = &mut pos;
                            let __t = *__p;
                            *__p += 1;
                            __t
                        };
                    }
                }
                break '__c25;
            }
            {
                let __p = &mut face;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    return hash;
}

pub(crate) extern "C" fn find_entropy(cube: CubeT) -> i32 {
    let mut count: i32 = 0;
    {
        let mut face: Color = RED;
        '__b27: loop {
            if !(face <= WHITE) {
                break '__b27;
            }
            '__c27: loop {
                {
                    let mut pos: i32 = 0;
                    '__b28: loop {
                        if !(pos < 8) {
                            break '__b28;
                        }
                        '__c28: loop {
                            if unsafe {
                                *unsafe { (*cube.add(face as usize)).offset(pos as isize) }
                            } != face
                            {
                                {
                                    let __p = &mut count;
                                    let __t = *__p;
                                    *__p += 1;
                                    __t
                                };
                            }
                            break '__c28;
                        }
                        {
                            let __p = &mut pos;
                            let __t = *__p;
                            *__p += 1;
                            __t
                        };
                    }
                }
                break '__c27;
            }
            {
                let __p = &mut face;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    return count;
}

pub(crate) extern "C" fn ecube_init(cube: CubeT) -> EcubeT {
    let ecube: EcubeT = unsafe { malloc(core::mem::size_of::<EcubeStruct>() as u64) } as EcubeT;
    unsafe { (*ecube).cube = cube };
    unsafe { (*ecube).entropy = find_entropy(cube) };
    unsafe { (*ecube).hash = cube_hash(cube) as i32 };
    return ecube;
}

pub(crate) extern "C" fn cube_clone(cube: CubeT) -> CubeT {
    let new_cube: CubeT =
        unsafe { malloc((core::mem::size_of::<*mut Color>() as u64).wrapping_mul(6 as u64)) }
            as CubeT;
    {
        let mut face: Color = RED;
        '__b29: loop {
            if !(face <= WHITE) {
                break '__b29;
            }
            '__c29: loop {
                unsafe {
                    *new_cube.add(face as usize) = unsafe {
                        malloc((core::mem::size_of::<Color>() as u64).wrapping_mul(8 as u64))
                    } as *mut Color
                };
                {
                    let mut pos: i32 = 0;
                    '__b30: loop {
                        if !(pos < 8) {
                            break '__b30;
                        }
                        '__c30: loop {
                            unsafe {
                                *unsafe { (*new_cube.add(face as usize)).offset(pos as isize) } = unsafe {
                                    *unsafe { (*cube.add(face as usize)).offset(pos as isize) }
                                }
                            };
                            break '__c30;
                        }
                        {
                            let __p = &mut pos;
                            let __t = *__p;
                            *__p += 1;
                            __t
                        };
                    }
                }
                break '__c29;
            }
            {
                let __p = &mut face;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    return new_cube;
}

extern "C" fn adjacent_right(rotating_face: Color, around: Color) -> Color {
    let r_around: Color = (around + 1 as u32) % 6 as u32;
    if r_around == (rotating_face + 3 as u32) % 6 as u32 || r_around == rotating_face {
        return (r_around + 1 as u32) % 6 as u32;
    }
    return r_around;
}

extern "C" fn adjacent_left(rotating_face: Color, around: Color) -> Color {
    let l_around: Color = (around + 5 as u32) % 6 as u32;
    if l_around == (rotating_face + 3 as u32) % 6 as u32 || l_around == rotating_face {
        return (l_around + 5 as u32) % 6 as u32;
    }
    return l_around;
}

extern "C" fn adjacent_cw(rotating_face: Color, around: Color) -> Color {
    if !(around != (rotating_face + 3 as u32) % 6 as u32) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"adjacent_cw".as_ptr() as *const i8,
                c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                29,
                c"around != REAR(rotating_face)".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if rotating_face % 2 as u32 == 1 as u32 {
        return adjacent_right(rotating_face, around);
    }
    return adjacent_left(rotating_face, around);
}

pub(crate) extern "C" fn rotate_face(cube: CubeT, face: Color, direction: Rotation) -> () {
    if !(cube as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rotate_face".as_ptr() as *const i8,
                c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                133,
                c"cube != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let g: Color = top[face as usize];
    let w: Color = adjacent_cw(face, g);
    let y: Color = adjacent_cw(face, w);
    let b: Color = adjacent_cw(face, y);
    let mut temp: Color;
    if direction == CW {
        '__b31: loop {
            '__c31: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(g as usize)).offset(0 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(g as usize)).offset(0 as isize) } =
                        unsafe { *unsafe { (*cube.add(w as usize)).offset(4 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(w as usize)).offset(4 as isize) } = tmp };
                break '__c31;
            }
            if !(0 != 0) {
                break '__b31;
            }
        }
        '__b32: loop {
            '__c32: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(g as usize)).offset(7 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(g as usize)).offset(7 as isize) } =
                        unsafe { *unsafe { (*cube.add(w as usize)).offset(3 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(w as usize)).offset(3 as isize) } = tmp };
                break '__c32;
            }
            if !(0 != 0) {
                break '__b32;
            }
        }
        '__b33: loop {
            '__c33: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(g as usize)).offset(6 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(g as usize)).offset(6 as isize) } =
                        unsafe { *unsafe { (*cube.add(w as usize)).offset(2 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(w as usize)).offset(2 as isize) } = tmp };
                break '__c33;
            }
            if !(0 != 0) {
                break '__b33;
            }
        }
        '__b34: loop {
            '__c34: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(b as usize)).offset(2 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(b as usize)).offset(2 as isize) } =
                        unsafe { *unsafe { (*cube.add(g as usize)).offset(0 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(g as usize)).offset(0 as isize) } = tmp };
                break '__c34;
            }
            if !(0 != 0) {
                break '__b34;
            }
        }
        '__b35: loop {
            '__c35: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(b as usize)).offset(1 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(b as usize)).offset(1 as isize) } =
                        unsafe { *unsafe { (*cube.add(g as usize)).offset(7 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(g as usize)).offset(7 as isize) } = tmp };
                break '__c35;
            }
            if !(0 != 0) {
                break '__b35;
            }
        }
        '__b36: loop {
            '__c36: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(b as usize)).offset(0 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(b as usize)).offset(0 as isize) } =
                        unsafe { *unsafe { (*cube.add(g as usize)).offset(6 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(g as usize)).offset(6 as isize) } = tmp };
                break '__c36;
            }
            if !(0 != 0) {
                break '__b36;
            }
        }
        '__b37: loop {
            '__c37: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(y as usize)).offset(6 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(y as usize)).offset(6 as isize) } =
                        unsafe { *unsafe { (*cube.add(b as usize)).offset(2 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(b as usize)).offset(2 as isize) } = tmp };
                break '__c37;
            }
            if !(0 != 0) {
                break '__b37;
            }
        }
        '__b38: loop {
            '__c38: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(y as usize)).offset(5 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(y as usize)).offset(5 as isize) } =
                        unsafe { *unsafe { (*cube.add(b as usize)).offset(1 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(b as usize)).offset(1 as isize) } = tmp };
                break '__c38;
            }
            if !(0 != 0) {
                break '__b38;
            }
        }
        '__b39: loop {
            '__c39: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(y as usize)).offset(4 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(y as usize)).offset(4 as isize) } =
                        unsafe { *unsafe { (*cube.add(b as usize)).offset(0 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(b as usize)).offset(0 as isize) } = tmp };
                break '__c39;
            }
            if !(0 != 0) {
                break '__b39;
            }
        }
        temp = unsafe { *unsafe { (*cube.add(face as usize)).offset(0 as isize) } };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(0 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(6 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(6 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(4 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(4 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(2 as isize) } }
        };
        unsafe { *unsafe { (*cube.add(face as usize)).offset(2 as isize) } = temp };
        temp = unsafe { *unsafe { (*cube.add(face as usize)).offset(1 as isize) } };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(1 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(7 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(7 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(5 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(5 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(3 as isize) } }
        };
        unsafe { *unsafe { (*cube.add(face as usize)).offset(3 as isize) } = temp };
    } else {
        '__b40: loop {
            '__c40: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(g as usize)).offset(0 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(g as usize)).offset(0 as isize) } =
                        unsafe { *unsafe { (*cube.add(b as usize)).offset(2 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(b as usize)).offset(2 as isize) } = tmp };
                break '__c40;
            }
            if !(0 != 0) {
                break '__b40;
            }
        }
        '__b41: loop {
            '__c41: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(g as usize)).offset(7 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(g as usize)).offset(7 as isize) } =
                        unsafe { *unsafe { (*cube.add(b as usize)).offset(1 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(b as usize)).offset(1 as isize) } = tmp };
                break '__c41;
            }
            if !(0 != 0) {
                break '__b41;
            }
        }
        '__b42: loop {
            '__c42: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(g as usize)).offset(6 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(g as usize)).offset(6 as isize) } =
                        unsafe { *unsafe { (*cube.add(b as usize)).offset(0 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(b as usize)).offset(0 as isize) } = tmp };
                break '__c42;
            }
            if !(0 != 0) {
                break '__b42;
            }
        }
        '__b43: loop {
            '__c43: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(w as usize)).offset(4 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(w as usize)).offset(4 as isize) } =
                        unsafe { *unsafe { (*cube.add(g as usize)).offset(0 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(g as usize)).offset(0 as isize) } = tmp };
                break '__c43;
            }
            if !(0 != 0) {
                break '__b43;
            }
        }
        '__b44: loop {
            '__c44: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(w as usize)).offset(3 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(w as usize)).offset(3 as isize) } =
                        unsafe { *unsafe { (*cube.add(g as usize)).offset(7 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(g as usize)).offset(7 as isize) } = tmp };
                break '__c44;
            }
            if !(0 != 0) {
                break '__b44;
            }
        }
        '__b45: loop {
            '__c45: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(w as usize)).offset(2 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(w as usize)).offset(2 as isize) } =
                        unsafe { *unsafe { (*cube.add(g as usize)).offset(6 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(g as usize)).offset(6 as isize) } = tmp };
                break '__c45;
            }
            if !(0 != 0) {
                break '__b45;
            }
        }
        '__b46: loop {
            '__c46: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(y as usize)).offset(6 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(y as usize)).offset(6 as isize) } =
                        unsafe { *unsafe { (*cube.add(w as usize)).offset(4 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(w as usize)).offset(4 as isize) } = tmp };
                break '__c46;
            }
            if !(0 != 0) {
                break '__b46;
            }
        }
        '__b47: loop {
            '__c47: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(y as usize)).offset(5 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(y as usize)).offset(5 as isize) } =
                        unsafe { *unsafe { (*cube.add(w as usize)).offset(3 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(w as usize)).offset(3 as isize) } = tmp };
                break '__c47;
            }
            if !(0 != 0) {
                break '__b47;
            }
        }
        '__b48: loop {
            '__c48: loop {
                let tmp: Color = unsafe { *unsafe { (*cube.add(y as usize)).offset(4 as isize) } };
                unsafe {
                    *unsafe { (*cube.add(y as usize)).offset(4 as isize) } =
                        unsafe { *unsafe { (*cube.add(w as usize)).offset(2 as isize) } }
                };
                unsafe { *unsafe { (*cube.add(w as usize)).offset(2 as isize) } = tmp };
                break '__c48;
            }
            if !(0 != 0) {
                break '__b48;
            }
        }
        temp = unsafe { *unsafe { (*cube.add(face as usize)).offset(0 as isize) } };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(0 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(2 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(2 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(4 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(4 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(6 as isize) } }
        };
        unsafe { *unsafe { (*cube.add(face as usize)).offset(6 as isize) } = temp };
        temp = unsafe { *unsafe { (*cube.add(face as usize)).offset(1 as isize) } };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(1 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(3 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(3 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(5 as isize) } }
        };
        unsafe {
            *unsafe { (*cube.add(face as usize)).offset(5 as isize) } =
                unsafe { *unsafe { (*cube.add(face as usize)).offset(7 as isize) } }
        };
        unsafe { *unsafe { (*cube.add(face as usize)).offset(7 as isize) } = temp };
    }
}

pub(crate) extern "C" fn new_cube_rotate_face(
    cube: CubeT,
    face: Color,
    direction: Rotation,
) -> CubeT {
    let new_cube: CubeT = cube_clone(cube);
    rotate_face(new_cube, face, direction);
    return new_cube;
}

pub(crate) extern "C" fn print_cube(cube: CubeT) -> () {
    {
        let mut face: Color = RED;
        '__b49: loop {
            if !(face <= WHITE) {
                break '__b49;
            }
            '__c49: loop {
                unsafe {
                    printf(
                        c"%c %c %c\n%c %c %c\n%c %c %c\n".as_ptr() as *mut i8 as *const i8,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(0 as isize) }
                        } as usize] as i32,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(1 as isize) }
                        } as usize] as i32,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(2 as isize) }
                        } as usize] as i32,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(7 as isize) }
                        } as usize] as i32,
                        color_code[face as usize] as i32,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(3 as isize) }
                        } as usize] as i32,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(6 as isize) }
                        } as usize] as i32,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(5 as isize) }
                        } as usize] as i32,
                        color_code[unsafe {
                            *unsafe { (*cube.add(face as usize)).offset(4 as isize) }
                        } as usize] as i32,
                    )
                };
                unsafe { printf(c"-----\n".as_ptr() as *mut i8 as *const i8) };
                break '__c49;
            }
            {
                let __p = &mut face;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
}

extern "C" fn adjacent_ccw(rotating_face: Color, around: Color) -> Color {
    if !(around != (rotating_face + 3 as u32) % 6 as u32) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"adjacent_ccw".as_ptr() as *const i8,
                c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                39,
                c"around != REAR(rotating_face)".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if rotating_face % 2 as u32 == 1 as u32 {
        return adjacent_left(rotating_face, around);
    }
    return adjacent_right(rotating_face, around);
}

pub(crate) extern "C" fn test_adj_functions() -> () {
    unsafe { printf(c"Testing adjacent_cw...\n".as_ptr() as *mut i8 as *const i8) };
    '__b50: loop {
        '__c50: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(RED, YELLOW) == BLUE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 273)
            };
            if !(adjacent_cw(RED, YELLOW) == BLUE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        273,
                        c"adjacent_cw(RED, YELLOW) == BLUE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c50;
        }
        if !(0 != 0) {
            break '__b50;
        }
    }
    '__b51: loop {
        '__c51: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(RED, BLUE) == GREEN".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 274)
            };
            if !(adjacent_cw(RED, BLUE) == GREEN) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        274,
                        c"adjacent_cw(RED, BLUE) == GREEN".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c51;
        }
        if !(0 != 0) {
            break '__b51;
        }
    }
    '__b52: loop {
        '__c52: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(RED, WHITE) == YELLOW".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 275)
            };
            if !(adjacent_cw(RED, WHITE) == YELLOW) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        275,
                        c"adjacent_cw(RED, WHITE) == YELLOW".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c52;
        }
        if !(0 != 0) {
            break '__b52;
        }
    }
    '__b53: loop {
        '__c53: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(RED, GREEN) == WHITE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 276)
            };
            if !(adjacent_cw(RED, GREEN) == WHITE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        276,
                        c"adjacent_cw(RED, GREEN) == WHITE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c53;
        }
        if !(0 != 0) {
            break '__b53;
        }
    }
    '__b54: loop {
        '__c54: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(GREEN, RED) == BLUE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 277)
            };
            if !(adjacent_cw(GREEN, RED) == BLUE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        277,
                        c"adjacent_cw(GREEN, RED) == BLUE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c54;
        }
        if !(0 != 0) {
            break '__b54;
        }
    }
    '__b55: loop {
        '__c55: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(GREEN, WHITE) == RED".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 278)
            };
            if !(adjacent_cw(GREEN, WHITE) == RED) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        278,
                        c"adjacent_cw(GREEN, WHITE) == RED".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c55;
        }
        if !(0 != 0) {
            break '__b55;
        }
    }
    '__b56: loop {
        '__c56: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(GREEN, ORANGE) == WHITE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 279)
            };
            if !(adjacent_cw(GREEN, ORANGE) == WHITE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        279,
                        c"adjacent_cw(GREEN, ORANGE) == WHITE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c56;
        }
        if !(0 != 0) {
            break '__b56;
        }
    }
    '__b57: loop {
        '__c57: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(GREEN, BLUE) == ORANGE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 280)
            };
            if !(adjacent_cw(GREEN, BLUE) == ORANGE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        280,
                        c"adjacent_cw(GREEN, BLUE) == ORANGE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c57;
        }
        if !(0 != 0) {
            break '__b57;
        }
    }
    '__b58: loop {
        '__c58: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(WHITE, ORANGE) == YELLOW".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 281)
            };
            if !(adjacent_cw(WHITE, ORANGE) == YELLOW) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        281,
                        c"adjacent_cw(WHITE, ORANGE) == YELLOW".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c58;
        }
        if !(0 != 0) {
            break '__b58;
        }
    }
    '__b59: loop {
        '__c59: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(WHITE, GREEN) == ORANGE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 282)
            };
            if !(adjacent_cw(WHITE, GREEN) == ORANGE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        282,
                        c"adjacent_cw(WHITE, GREEN) == ORANGE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c59;
        }
        if !(0 != 0) {
            break '__b59;
        }
    }
    '__b60: loop {
        '__c60: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(YELLOW, WHITE) == ORANGE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 283)
            };
            if !(adjacent_cw(YELLOW, WHITE) == ORANGE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        283,
                        c"adjacent_cw(YELLOW, WHITE) == ORANGE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c60;
        }
        if !(0 != 0) {
            break '__b60;
        }
    }
    '__b61: loop {
        '__c61: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_cw(YELLOW, RED) == WHITE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 284)
            };
            if !(adjacent_cw(YELLOW, RED) == WHITE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        284,
                        c"adjacent_cw(YELLOW, RED) == WHITE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c61;
        }
        if !(0 != 0) {
            break '__b61;
        }
    }
    unsafe { printf(c"Testing adjacent_ccw...\n".as_ptr() as *mut i8 as *const i8) };
    '__b62: loop {
        '__c62: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(RED, BLUE) == YELLOW".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 287)
            };
            if !(adjacent_ccw(RED, BLUE) == YELLOW) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        287,
                        c"adjacent_ccw(RED, BLUE) == YELLOW".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c62;
        }
        if !(0 != 0) {
            break '__b62;
        }
    }
    '__b63: loop {
        '__c63: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(RED, GREEN == BLUE)".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 288)
            };
            if (adjacent_ccw(RED, GREEN as i32 == BLUE as i32) == 0) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        288,
                        c"adjacent_ccw(RED, GREEN == BLUE)".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c63;
        }
        if !(0 != 0) {
            break '__b63;
        }
    }
    '__b64: loop {
        '__c64: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(RED, YELLOW) == WHITE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 289)
            };
            if !(adjacent_ccw(RED, YELLOW) == WHITE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        289,
                        c"adjacent_ccw(RED, YELLOW) == WHITE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c64;
        }
        if !(0 != 0) {
            break '__b64;
        }
    }
    '__b65: loop {
        '__c65: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(RED, WHITE) == GREEN".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 290)
            };
            if !(adjacent_ccw(RED, WHITE) == GREEN) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        290,
                        c"adjacent_ccw(RED, WHITE) == GREEN".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c65;
        }
        if !(0 != 0) {
            break '__b65;
        }
    }
    '__b66: loop {
        '__c66: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(GREEN, BLUE) == RED".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 291)
            };
            if !(adjacent_ccw(GREEN, BLUE) == RED) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        291,
                        c"adjacent_ccw(GREEN, BLUE) == RED".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c66;
        }
        if !(0 != 0) {
            break '__b66;
        }
    }
    '__b67: loop {
        '__c67: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(GREEN, RED) == WHITE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 292)
            };
            if !(adjacent_ccw(GREEN, RED) == WHITE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        292,
                        c"adjacent_ccw(GREEN, RED) == WHITE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c67;
        }
        if !(0 != 0) {
            break '__b67;
        }
    }
    '__b68: loop {
        '__c68: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(GREEN, WHITE) == ORANGE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 293)
            };
            if !(adjacent_ccw(GREEN, WHITE) == ORANGE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        293,
                        c"adjacent_ccw(GREEN, WHITE) == ORANGE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c68;
        }
        if !(0 != 0) {
            break '__b68;
        }
    }
    '__b69: loop {
        '__c69: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(GREEN, ORANGE) == BLUE".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 294)
            };
            if !(adjacent_ccw(GREEN, ORANGE) == BLUE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        294,
                        c"adjacent_ccw(GREEN, ORANGE) == BLUE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c69;
        }
        if !(0 != 0) {
            break '__b69;
        }
    }
    '__b70: loop {
        '__c70: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(WHITE, YELLOW) == ORANGE".as_ptr() as
                        *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 295)
            };
            if !(adjacent_ccw(WHITE, YELLOW) == ORANGE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        295,
                        c"adjacent_ccw(WHITE, YELLOW) == ORANGE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c70;
        }
        if !(0 != 0) {
            break '__b70;
        }
    }
    '__b71: loop {
        '__c71: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(WHITE, ORANGE) == GREEN".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 296)
            };
            if !(adjacent_ccw(WHITE, ORANGE) == GREEN) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        296,
                        c"adjacent_ccw(WHITE, ORANGE) == GREEN".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c71;
        }
        if !(0 != 0) {
            break '__b71;
        }
    }
    '__b72: loop {
        '__c72: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(YELLOW, ORANGE) == WHITE".as_ptr() as
                        *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 297)
            };
            if !(adjacent_ccw(YELLOW, ORANGE) == WHITE) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        297,
                        c"adjacent_ccw(YELLOW, ORANGE) == WHITE".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c72;
        }
        if !(0 != 0) {
            break '__b72;
        }
    }
    '__b73: loop {
        '__c73: loop {
            unsafe {
                printf(c"asserting %s at %s:%d\n".as_ptr() as *mut i8 as
                        *const i8,
                    c"adjacent_ccw(YELLOW, WHITE) == RED".as_ptr() as *mut i8,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/rubiksolver/rubik_model.c".as_ptr()
                        as *mut i8, 298)
            };
            if !(adjacent_ccw(YELLOW, WHITE) == RED) as i32 as i64 != 0 {
                unsafe {
                    __assert_rtn(
                        c"test_adj_functions".as_ptr() as *const i8,
                        c"rubik_model.c".as_ptr() as *mut i8 as *const i8,
                        298,
                        c"adjacent_ccw(YELLOW, WHITE) == RED".as_ptr() as *mut i8 as *const i8,
                    )
                }
            } else {
                {
                    let _ = 0;
                }
            };
            break '__c73;
        }
        if !(0 != 0) {
            break '__b73;
        }
    }
}

pub(crate) extern "C" fn cube_free(cube: CubeT) -> () {
    {
        let mut face: Color = RED;
        '__b74: loop {
            if !(face <= WHITE) {
                break '__b74;
            }
            '__c74: loop {
                unsafe { free(unsafe { *cube.add(face as usize) } as *mut ()) };
                break '__c74;
            }
            {
                let __p = &mut face;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    unsafe { free(cube as *mut ()) };
}
