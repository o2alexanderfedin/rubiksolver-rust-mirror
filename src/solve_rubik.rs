use super::*;
use crate::hash::helpers_h::{r#false, r#true};
use crate::rubik_model_h::{CubeT, EcubeStruct, EcubeT};

pub(crate) extern "C" fn is_better(ec1: *const (), ec2: *const ()) -> bool {
    let ecube1: *const EcubeStruct = ec1 as EcubeT as *const EcubeStruct;
    let ecube2: *const EcubeStruct = ec2 as EcubeT as *const EcubeStruct;
    if unsafe { (*ecube1).entropy } < unsafe { (*ecube2).entropy } {
        return r#true;
    } else {
        return r#false;
    }
}

pub(crate) extern "C" fn hash_function(element: *const ()) -> u32 {
    let ecube: *const EcubeStruct = element as EcubeT as *const EcubeStruct;
    return unsafe { (*ecube).hash } as u32;
}

pub(crate) extern "C" fn ecube_compare_equal(ec1: *const (), ec2: *const ()) -> bool {
    let ecube1: EcubeT = ec1 as EcubeT;
    let ecube2: EcubeT = ec2 as EcubeT;
    if !(ecube1 as *mut () != 0 as *mut () && ecube2 as *mut () != 0 as *mut ()) as i32 as i64 != 0
    {
        unsafe {
            __assert_rtn(
                c"ecube_compare_equal".as_ptr() as *const i8,
                c"solve_rubik.c".as_ptr() as *mut i8 as *const i8,
                29,
                c"ecube1 != NULL && ecube2 != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if unsafe { (*ecube1).entropy } != unsafe { (*ecube2).entropy } {
        return r#false;
    }
    return unsafe {
        cube_compare_equal(
            unsafe { (*ecube1).cube } as *mut () as CubeT,
            unsafe { (*ecube2).cube } as *mut () as CubeT,
        )
    };
}
