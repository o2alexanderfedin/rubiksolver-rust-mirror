use super::*;
use crate::hash::hash::{hash_delete, hash_element_exists, hash_init, hash_insert};
use crate::hash::hash_h::HashT;
use crate::heap::heap::{heap_delete_min, heap_init, heap_insert, heap_is_empty};
use crate::heap::heap_h::HeapT;
use crate::rubik_model::{ecube_init, new_cube_rotate_face, populate_specific};
use crate::rubik_model_h::{
    Color, CubeT, EcubeStruct, Rotation, BLUE, GREEN, ORANGE, RED, WHITE, YELLOW,
};
use crate::solve_rubik::{ecube_compare_equal, hash_function, is_better};

pub(crate) extern "C" fn __main_inner() -> i32 {
    let cube_data: [[u32; 8]; 6] = [
        [RED, RED, RED, RED, RED, RED, RED, RED],
        [GREEN, YELLOW, BLUE, ORANGE, ORANGE, YELLOW, GREEN, GREEN],
        [BLUE, BLUE, BLUE, ORANGE, ORANGE, GREEN, ORANGE, BLUE],
        [WHITE, WHITE, WHITE, GREEN, GREEN, WHITE, YELLOW, BLUE],
        [ORANGE, GREEN, BLUE, YELLOW, YELLOW, YELLOW, YELLOW, BLUE],
        [YELLOW, ORANGE, WHITE, WHITE, WHITE, WHITE, GREEN, ORANGE],
    ];
    let mut count_explored: i32 = 0;
    let mut count_unexplored: i32 = 1;
    let cube: CubeT = populate_specific(&raw const cube_data[0 as usize] as *const [u32; 8]);
    let ecube: *const EcubeStruct = ecube_init(cube) as *const EcubeStruct;
    let unexplored_hash: HashT = hash_init(33554432 as u32, Some(hash_function));
    let unexplored: HeapT = heap_init(5000, Some(is_better));
    heap_insert(unexplored, ecube as *const ());
    hash_insert(unexplored_hash, ecube as *const ());
    let explored_hash: HashT = hash_init(33554432 as u32, Some(hash_function));
    while (heap_is_empty(unexplored) == 0) as i32 != 0 {
        unsafe {
            printf(
                c"Unexplored nodes = %6d\n".as_ptr() as *mut i8 as *const i8,
                count_unexplored,
            )
        };
        let x: *const EcubeStruct =
            heap_delete_min(unsafe { &mut *unexplored }) as *const EcubeStruct;
        hash_delete(unexplored_hash, x as *const (), Some(ecube_compare_equal));
        {
            let __p = &mut count_unexplored;
            let __t = *__p;
            *__p -= 1;
            __t
        };
        unsafe {
            printf(
                c"Entropy of x: %d\n".as_ptr() as *mut i8 as *const i8,
                unsafe { (*x).entropy },
            )
        };
        if unsafe { (*x).entropy } == 0 {
            unsafe { printf(c"Found goal.\n".as_ptr() as *mut i8 as *const i8) };
            unsafe { exit(0) };
        }
        hash_insert(explored_hash, x as *const ());
        {
            let __p = &mut count_explored;
            let __t = *__p;
            *__p += 1;
            __t
        };
        unsafe {
            printf(
                c"Explored nodes = %6d\n".as_ptr() as *mut i8 as *const i8,
                count_explored,
            )
        };
        {
            let mut face: Color = 0;
            '__b76: loop {
                if !(face <= 5 as u32) {
                    break '__b76;
                }
                '__c76: loop {
                    {
                        let mut dir: Rotation = 0;
                        '__b77: loop {
                            if !(dir <= 1 as u32) {
                                break '__b77;
                            }
                            '__c77: loop {
                                let new_cube: CubeT =
                                    new_cube_rotate_face(unsafe { (*x).cube }, face, dir);
                                let y: *const EcubeStruct =
                                    ecube_init(new_cube) as *const EcubeStruct;
                                if hash_element_exists(
                                    explored_hash,
                                    y as *const (),
                                    Some(ecube_compare_equal),
                                ) != 0
                                {
                                    break '__c77;
                                }
                                if (hash_element_exists(
                                    unexplored_hash,
                                    y as *const (),
                                    Some(ecube_compare_equal),
                                ) == 0) as i32
                                    != 0
                                {
                                    heap_insert(unexplored, y as *const ());
                                    hash_insert(unexplored_hash, y as *const ());
                                    {
                                        let __p = &mut count_unexplored;
                                        let __t = *__p;
                                        *__p += 1;
                                        __t
                                    };
                                }
                                break '__c77;
                            }
                            {
                                let __p = &mut dir;
                                let __t = *__p;
                                *__p = (*__p).wrapping_add(1);
                                __t
                            };
                        }
                    }
                    break '__c76;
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
}
