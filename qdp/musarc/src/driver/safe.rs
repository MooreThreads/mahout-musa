use std::ffi::c_void;

unsafe extern "C" {
    fn musaStreamDestroy(stream: *mut c_void) -> i32;
}

pub struct CudaStream {
    pub stream: usize,
}

impl Drop for CudaStream {
    fn drop(&mut self) {
        if self.stream != 0 {
            unsafe {
                let ret = musaStreamDestroy(self.stream as *mut c_void);
                if ret != 0 {
                    eprintln!("Warning: musaStreamDestroy failed: {}", ret);
                }
            }
        }
    }
}

unsafe impl Send for CudaStream {}
unsafe impl Sync for CudaStream {}
