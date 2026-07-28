use super::*;
use crate::hash::hash_h::{BucketElementStruct, BucketElementT, BucketT, HashStruct, HashT};
use crate::hash::helpers_h::{r#false, r#true};
use crate::solve_rubik::hash_function;
use crate::{__assert_rtn, __builtin___memset_chk, __builtin_object_size, free, malloc, printf};

pub(crate) extern "C" fn hash_init(
    max_key: u32,
    hash_function: Option<unsafe extern "C" fn(*const ()) -> u32>,
) -> HashT {
    let hash: HashT = unsafe { malloc(core::mem::size_of::<HashStruct>() as u64) } as HashT;
    unsafe {
        (*hash).buckets = unsafe {
            malloc(
                (core::mem::size_of::<BucketT>() as u64)
                    .wrapping_mul(max_key.wrapping_add(1 as u32) as u64),
            )
        } as *mut BucketT
    };
    unsafe {
        __builtin___memset_chk(
            unsafe { (*hash).buckets } as *mut (),
            0,
            (core::mem::size_of::<BucketT>() as u64)
                .wrapping_mul(max_key.wrapping_add(1 as u32) as u64),
            unsafe { __builtin_object_size(unsafe { (*hash).buckets } as *const (), 0) },
        )
    };
    unsafe { (*hash).hash_function = hash_function };
    unsafe { (*hash).max_key = max_key };
    return hash;
}

pub(crate) extern "C" fn hash_insert(hash: HashT, element: *const ()) -> bool {
    if !(hash as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"hash_insert".as_ptr() as *const i8,
                c"hash.c".as_ptr() as *mut i8 as *const i8,
                37,
                c"hash != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let ix: u32 = unsafe { (unsafe { (*hash).hash_function.unwrap() })(element) };
    if !(ix <= unsafe { (*hash).max_key }) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"hash_insert".as_ptr() as *const i8,
                c"hash.c".as_ptr() as *mut i8 as *const i8,
                39,
                c"ix <= hash->max_key".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut new_elem: BucketElementT = core::ptr::null_mut();
    let mut parent: BucketElementT = core::ptr::null_mut();
    if unsafe { *unsafe { (*hash).buckets.add(ix as usize) } } as *mut () == 0 as *mut () {
        unsafe {
            *unsafe { (*hash).buckets.add(ix as usize) } =
                unsafe { malloc(core::mem::size_of::<BucketElementStruct>() as u64) } as BucketT
        };
        new_elem = unsafe { *unsafe { (*hash).buckets.add(ix as usize) } };
    } else {
        parent = unsafe { *unsafe { (*hash).buckets.add(ix as usize) } };
        while unsafe { (*parent).next } as *mut () != 0 as *mut () {
            parent = unsafe { (*parent).next };
        }
        unsafe {
            (*parent).next = unsafe { malloc(core::mem::size_of::<BucketElementStruct>() as u64) }
                as BucketElementT
        };
        new_elem = unsafe { (*parent).next };
    }
    unsafe { (*new_elem).element = element as *mut () };
    unsafe { (*new_elem).next = 0 as *mut () as *mut BucketElementStruct };
    '__b1: loop {
        '__c1: loop {
            break '__c1;
        }
        if !(0 != 0) {
            break '__b1;
        }
    }
    return r#true;
}

pub(crate) extern "C" fn hash_element_exists(
    hash: HashT,
    element: *const (),
    compare_equal: Option<unsafe extern "C" fn(*const (), *const ()) -> u32>,
) -> bool {
    if !(hash as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"hash_element_exists".as_ptr() as *const i8,
                c"hash.c".as_ptr() as *mut i8 as *const i8,
                63,
                c"hash != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let ix: i32 = unsafe { (unsafe { (*hash).hash_function.unwrap() })(element) } as i32;
    if !(ix as u32 <= unsafe { (*hash).max_key }) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"hash_element_exists".as_ptr() as *const i8,
                c"hash.c".as_ptr() as *mut i8 as *const i8,
                65,
                c"ix <= hash->max_key".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut curr: BucketElementT = unsafe { *unsafe { (*hash).buckets.offset(ix as isize) } };
    '__b2: loop {
        '__c2: loop {
            break '__c2;
        }
        if !(0 != 0) {
            break '__b2;
        }
    }
    if curr as u32 == 3 as u32 {
        unsafe { printf(c"Target acquired\n".as_ptr() as *mut i8 as *const i8) };
    }
    while curr as *mut () != 0 as *mut () {
        if unsafe { compare_equal.unwrap()(unsafe { (*curr).element } as *const (), element) } != 0
        {
            return r#true;
        }
        curr = unsafe { (*curr).next };
    }
    return r#false;
}

pub(crate) extern "C" fn hash_delete(
    hash: HashT,
    element: *const (),
    compare_equal: Option<unsafe extern "C" fn(*const (), *const ()) -> u32>,
) -> bool {
    if !(hash as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"hash_delete".as_ptr() as *const i8,
                c"hash.c".as_ptr() as *mut i8 as *const i8,
                82,
                c"hash != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let ix: i32 = unsafe { (unsafe { (*hash).hash_function.unwrap() })(element) } as i32;
    if !(ix as u32 <= unsafe { (*hash).max_key }) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"hash_delete".as_ptr() as *const i8,
                c"hash.c".as_ptr() as *mut i8 as *const i8,
                84,
                c"ix <= hash->max_key".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut curr: BucketElementT = unsafe { *unsafe { (*hash).buckets.offset(ix as isize) } };
    if curr as *mut () != 0 as *mut () {
        if unsafe { compare_equal.unwrap()(unsafe { (*curr).element } as *const (), element) } != 0
        {
            if unsafe { (*curr).next } as *mut () == 0 as *mut () {
                '__b4: loop {
                    '__c4: loop {
                        break '__c4;
                    }
                    if !(0 != 0) {
                        break '__b4;
                    }
                }
                unsafe {
                    *unsafe { (*hash).buckets.offset(ix as isize) } = 0 as *mut () as BucketT
                };
            } else {
                unsafe {
                    *unsafe { (*hash).buckets.offset(ix as isize) } = unsafe { (*curr).next }
                };
            }
            unsafe { free(curr as *mut ()) };
            '__b5: loop {
                '__c5: loop {
                    break '__c5;
                }
                if !(0 != 0) {
                    break '__b5;
                }
            }
            return r#true;
        }
    } else {
        '__b6: loop {
            '__c6: loop {
                break '__c6;
            }
            if !(0 != 0) {
                break '__b6;
            }
        }
        return r#false;
    }
    while curr as *mut () != 0 as *mut () && unsafe { (*curr).next } as *mut () != 0 as *mut () {
        if unsafe {
            compare_equal.unwrap()(
                unsafe { (*unsafe { (*curr).next }).element } as *const (),
                element,
            )
        } != 0
        {
            let del: BucketElementT = unsafe { (*curr).next };
            unsafe { (*curr).next = unsafe { (*del).next } };
            '__b8: loop {
                '__c8: loop {
                    break '__c8;
                }
                if !(0 != 0) {
                    break '__b8;
                }
            }
            unsafe { free(del as *mut ()) };
            '__b9: loop {
                '__c9: loop {
                    break '__c9;
                }
                if !(0 != 0) {
                    break '__b9;
                }
            }
            return r#true;
        }
        curr = unsafe { (*curr).next };
    }
    '__b10: loop {
        '__c10: loop {
            break '__c10;
        }
        if !(0 != 0) {
            break '__b10;
        }
    }
    return r#false;
}

pub(crate) extern "C" fn hash_free(hash: HashT) -> () {
    {
        let mut i: i32 = 0;
        '__b11: loop {
            if !(i as u32 <= unsafe { (*hash).max_key }) {
                break '__b11;
            }
            '__c11: loop {
                let mut curr: BucketElementT = core::ptr::null_mut();
                let mut painted: BucketElementT = core::ptr::null_mut();
                curr = unsafe { *unsafe { (*hash).buckets.offset(i as isize) } };
                while curr as *mut () != 0 as *mut () {
                    painted = curr;
                    curr = unsafe { (*curr).next };
                    unsafe { free(painted as *mut ()) };
                }
                break '__c11;
            }
            {
                let __p = &mut i;
                let __t = *__p;
                *__p += 1;
                __t
            };
        }
    }
    unsafe { free(unsafe { (*hash).buckets } as *mut ()) };
    unsafe { free(hash as *mut ()) };
}
