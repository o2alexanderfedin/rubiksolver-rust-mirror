use super::*;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BucketElementStruct {
    pub(crate) element: *mut (),
    pub(crate) next: *mut BucketElementStruct,
}

pub(crate) type BucketElementT = *mut BucketElementStruct;

pub(crate) type BucketT = BucketElementT;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct HashStruct {
    pub(crate) buckets: *mut BucketT,
    pub(crate) hash_function: Option<unsafe extern "C" fn(*const ()) -> u32>,
    pub(crate) max_key: u32,
}

pub(crate) type HashT = *mut HashStruct;
