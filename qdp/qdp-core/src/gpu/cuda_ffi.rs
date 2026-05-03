use std::ffi::c_void;

pub(crate) const CUDA_MEMCPY_HOST_TO_DEVICE: u32 = 1;
pub(crate) const CUDA_EVENT_DISABLE_TIMING: u32 = 0x02;
pub(crate) const CUDA_EVENT_DEFAULT: u32 = 0x00;
#[allow(dead_code)]
pub(crate) const CUDA_MEMORY_TYPE_DEVICE: i32 = 2;
#[allow(dead_code)]
pub(crate) const CUDA_MEMORY_TYPE_MANAGED: i32 = 3;

#[allow(dead_code)]
#[repr(C)]
pub(crate) struct CudaPointerAttributes {
    pub memory_type: i32,
    pub device: i32,
    pub device_pointer: *mut c_void,
    pub host_pointer: *mut c_void,
    pub is_managed: i32,
    pub allocation_flags: u32,
}

pub(crate) const CUDA_SUCCESS: i32 = 0;
#[allow(dead_code)]
pub(crate) const CUDA_ERROR_NOT_READY: i32 = 34;

unsafe extern "C" {
    #[link_name = "musaHostAlloc"]
    pub(crate) fn cudaHostAlloc(pHost: *mut *mut c_void, size: usize, flags: u32) -> i32;
    #[link_name = "musaFreeHost"]
    pub(crate) fn cudaFreeHost(ptr: *mut c_void) -> i32;

    #[allow(dead_code)]
    #[link_name = "musaPointerGetAttributes"]
    pub(crate) fn cudaPointerGetAttributes(
        attributes: *mut CudaPointerAttributes,
        ptr: *const c_void,
    ) -> i32;

    #[link_name = "musaMemGetInfo"]
    pub(crate) fn cudaMemGetInfo(free: *mut usize, total: *mut usize) -> i32;

    #[link_name = "musaMemcpyAsync"]
    pub(crate) fn cudaMemcpyAsync(
        dst: *mut c_void,
        src: *const c_void,
        count: usize,
        kind: u32,
        stream: *mut c_void,
    ) -> i32;

    #[link_name = "musaEventCreateWithFlags"]
    pub(crate) fn cudaEventCreateWithFlags(event: *mut *mut c_void, flags: u32) -> i32;
    #[link_name = "musaEventRecord"]
    pub(crate) fn cudaEventRecord(event: *mut c_void, stream: *mut c_void) -> i32;
    #[link_name = "musaEventDestroy"]
    pub(crate) fn cudaEventDestroy(event: *mut c_void) -> i32;
    #[link_name = "musaStreamWaitEvent"]
    pub(crate) fn cudaStreamWaitEvent(stream: *mut c_void, event: *mut c_void, flags: u32) -> i32;
    #[link_name = "musaStreamSynchronize"]
    pub(crate) fn cudaStreamSynchronize(stream: *mut c_void) -> i32;

    #[link_name = "musaMemsetAsync"]
    pub(crate) fn cudaMemsetAsync(
        devPtr: *mut c_void,
        value: i32,
        count: usize,
        stream: *mut c_void,
    ) -> i32;

    #[allow(dead_code)]
    #[link_name = "musaEventQuery"]
    pub(crate) fn cudaEventQuery(event: *mut c_void) -> i32;

    #[link_name = "musaEventSynchronize"]
    pub(crate) fn cudaEventSynchronize(event: *mut c_void) -> i32;

    #[link_name = "musaEventElapsedTime"]
    pub(crate) fn cudaEventElapsedTime(ms: *mut f32, start: *mut c_void, end: *mut c_void) -> i32;
}
