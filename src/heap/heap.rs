use super::*;
use crate::hash::helpers_h::{r#false, r#true};
use crate::heap::heap_h::HeapT;
use crate::{
    __assert_rtn, __builtin___memcpy_chk, __builtin___memset_chk, __builtin_object_size, free,
    malloc,
};

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct HeapStruct {
    pub(crate) head: *mut *mut (),
    pub(crate) capacity: i32,
    pub(crate) last: i32,
    pub(crate) is_smaller: Option<unsafe extern "C" fn(*const (), *const ()) -> u32>,
}

pub(crate) extern "C" fn heap_init(
    init_size: i32,
    is_smaller: Option<unsafe extern "C" fn(*const (), *const ()) -> u32>,
) -> HeapT {
    let heap: HeapT = unsafe { malloc(core::mem::size_of::<HeapStruct>() as u64) } as HeapT;
    unsafe {
        (*heap).head = unsafe {
            malloc((init_size as u64).wrapping_mul(core::mem::size_of::<*mut ()>() as u64))
        } as *mut *mut ()
    };
    unsafe {
        __builtin___memset_chk(
            unsafe { (*heap).head } as *mut (),
            0,
            init_size as u64 * core::mem::size_of::<*mut ()>() as u64,
            unsafe { __builtin_object_size(unsafe { (*heap).head } as *const (), 0) },
        )
    };
    unsafe { (*heap).capacity = init_size };
    unsafe { (*heap).last = -1 };
    unsafe { (*heap).is_smaller = is_smaller };
    return heap;
}

pub(crate) extern "C" fn heap_grow(heap: HeapT) -> bool {
    if !(heap as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"heap_grow".as_ptr() as *const i8,
                c"heap.c".as_ptr() as *mut i8 as *const i8,
                38,
                c"heap != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let tmp: *mut *mut () = unsafe {
        malloc(
            (unsafe { (*heap).capacity } as f32 * 1.5 * core::mem::size_of::<*mut ()>() as f32)
                as u64,
        )
    } as *mut *mut ();
    unsafe {
        __builtin___memset_chk(
            tmp as *mut (),
            0,
            (unsafe { (*heap).capacity } as f32 * 1.5 * core::mem::size_of::<*mut ()>() as f32)
                as u64,
            unsafe { __builtin_object_size(tmp as *const (), 0) },
        )
    };
    unsafe {
        __builtin___memcpy_chk(
            tmp as *mut (),
            unsafe { (*heap).head } as *const (),
            unsafe { (*heap).capacity } as u64 * core::mem::size_of::<*mut ()>() as u64,
            unsafe { __builtin_object_size(tmp as *const (), 0) },
        )
    };
    if tmp as *mut () != 0 as *mut () {
        unsafe { free(unsafe { (*heap).head } as *mut ()) };
        unsafe { (*heap).head = tmp };
        unsafe { (*heap).capacity = (unsafe { (*heap).capacity } as f32 * 1.5) as i32 };
        '__b13: loop {
            '__c13: loop {
                break '__c13;
            }
            if !(0 != 0) {
                break '__b13;
            }
        }
        return r#true;
    } else {
        '__b14: loop {
            '__c14: loop {
                break '__c14;
            }
            if !(0 != 0) {
                break '__b14;
            }
        }
        return r#false;
    }
}

pub(crate) extern "C" fn heap_insert(heap: HeapT, element: *const ()) -> bool {
    if !(heap as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"heap_insert".as_ptr() as *const i8,
                c"heap.c".as_ptr() as *mut i8 as *const i8,
                59,
                c"heap != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut parent: i32 = 0;
    let mut son: i32 = unsafe { (*heap).last } + 1;
    if unsafe { (*heap).capacity } <= son {
        if (heap_grow(heap) == 0) as i32 != 0 {
            return r#false;
        }
    }
    unsafe { *unsafe { (*heap).head.offset(son as isize) } = element as *mut () };
    parent = (son - 1) / 2;
    while parent >= 0
        && unsafe {
            (unsafe { (*heap).is_smaller.unwrap() })(
                unsafe { *unsafe { (*heap).head.offset(son as isize) } } as *const (),
                unsafe { *unsafe { (*heap).head.offset(parent as isize) } } as *const (),
            )
        } != 0
    {
        '__b16: loop {
            '__c16: loop {
                let tmp: *mut () = unsafe { *unsafe { (*heap).head.offset(parent as isize) } };
                unsafe {
                    *unsafe { (*heap).head.offset(parent as isize) } =
                        unsafe { *unsafe { (*heap).head.offset(son as isize) } }
                };
                unsafe { *unsafe { (*heap).head.offset(son as isize) } = tmp };
                break '__c16;
            }
            if !(0 != 0) {
                break '__b16;
            }
        }
        son = parent;
        parent = (son - 1) / 2;
    }
    unsafe { (*heap).last += 1 };
    '__b17: loop {
        '__c17: loop {
            break '__c17;
        }
        if !(0 != 0) {
            break '__b17;
        }
    }
    return r#true;
}

pub(crate) extern "C" fn heap_delete_min(heap: &mut HeapStruct) -> *mut () {
    if !((*heap).head as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"heap_delete_min".as_ptr() as *const i8,
                c"heap.c".as_ptr() as *mut i8 as *const i8,
                84,
                c"heap->head != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut min: *mut () = 0 as *mut ();
    let mut parent: i32 = 0;
    let mut son1: i32 = 0;
    let mut son2: i32 = 0;
    let mut son: i32 = 0;
    min = unsafe { *(*heap).head.offset(parent as isize) };
    unsafe {
        *(*heap).head.offset(parent as isize) =
            unsafe { *(*heap).head.offset((*heap).last as isize) }
    };
    unsafe { *(*heap).head.offset((*heap).last as isize) = 0 as *mut () };
    (*heap).last -= 1;
    '__b18: loop {
        '__c18: loop {
            son1 = 2 * parent + 1;
            son2 = 2 * parent + 2;
            if son1 <= (*heap).last {
                if son2 <= (*heap).last {
                    son = if unsafe {
                        (*heap).is_smaller.unwrap()(
                            unsafe { *(*heap).head.offset(son1 as isize) } as *const (),
                            unsafe { *(*heap).head.offset(son2 as isize) } as *const (),
                        )
                    } != 0
                    {
                        son1
                    } else {
                        son2
                    };
                } else {
                    son = son1;
                }
            } else {
                break '__b18;
            }
            if unsafe {
                (*heap).is_smaller.unwrap()(
                    unsafe { *(*heap).head.offset(son as isize) } as *const (),
                    unsafe { *(*heap).head.offset(parent as isize) } as *const (),
                )
            } != 0
            {
                '__b19: loop {
                    '__c19: loop {
                        let tmp: *mut () = unsafe { *(*heap).head.offset(parent as isize) };
                        unsafe {
                            *(*heap).head.offset(parent as isize) =
                                unsafe { *(*heap).head.offset(son as isize) }
                        };
                        unsafe { *(*heap).head.offset(son as isize) = tmp };
                        break '__c19;
                    }
                    if !(0 != 0) {
                        break '__b19;
                    }
                }
            }
            parent = son;
            break '__c18;
        }
    }
    '__b20: loop {
        '__c20: loop {
            break '__c20;
        }
        if !(0 != 0) {
            break '__b20;
        }
    }
    return min;
}

pub(crate) extern "C" fn heap_find_min(heap: &HeapStruct) -> *mut () {
    if !((*heap).head as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"heap_find_min".as_ptr() as *const i8,
                c"heap.c".as_ptr() as *mut i8 as *const i8,
                120,
                c"heap->head != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    return unsafe { *(*heap).head.offset(0 as isize) };
}

pub(crate) extern "C" fn heap_is_empty(heap: HeapT) -> bool {
    if !(heap as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"heap_is_empty".as_ptr() as *const i8,
                c"heap.c".as_ptr() as *mut i8 as *const i8,
                114,
                c"heap != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    return unsafe { (*heap).last } == -1;
}

pub(crate) extern "C" fn heap_free(heap: HeapT) -> () {
    unsafe { free(unsafe { (*heap).head } as *mut ()) };
    unsafe { free(heap as *mut ()) };
}
