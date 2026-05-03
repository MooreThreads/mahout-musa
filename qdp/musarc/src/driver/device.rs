use super::slice::{CudaSlice, CudaSliceMut};
use super::safe::CudaStream;
use super::traits::{DeviceRepr, ValidAsZeroBits};
use std::ffi::c_void;
use std::sync::Arc;

unsafe extern "C" {
    fn musaSetDevice(device: i32) -> i32;
    fn musaGetDevice(device: *mut i32) -> i32;
    fn musaMalloc(devPtr: *mut *mut c_void, size: usize) -> i32;
    fn musaMemcpy(dst: *mut c_void, src: *const c_void, count: usize, kind: u32) -> i32;
    fn musaMemset(devPtr: *mut c_void, value: i32, count: usize) -> i32;
    fn musaDeviceSynchronize() -> i32;
    fn musaStreamCreate(pStream: *mut *mut c_void) -> i32;
    fn musaStreamDestroy(stream: *mut c_void) -> i32;
    fn musaStreamSynchronize(stream: *mut c_void) -> i32;
}

const MUSA_MEMCPY_HOST_TO_DEVICE: u32 = 1;
const MUSA_MEMCPY_DEVICE_TO_HOST: u32 = 2;

pub struct CudaDevice {
    ordinal: usize,
}

impl CudaDevice {
    pub fn new(ordinal: usize) -> Result<Arc<Self>, Box<dyn std::error::Error>> {
        unsafe {
            let ret = musaSetDevice(ordinal as i32);
            if ret != 0 {
                return Err(format!("musaSetDevice({}) failed: {}", ordinal, ret).into());
            }
        }
        Ok(Arc::new(Self { ordinal }))
    }

    pub fn ordinal(&self) -> usize {
        self.ordinal
    }

    pub unsafe fn alloc<T: DeviceRepr>(&self, len: usize) -> Result<CudaSlice<T>, Box<dyn std::error::Error>> {
        let bytes = len * std::mem::size_of::<T>();
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let ret = unsafe { musaMalloc(&mut ptr, bytes) };
        if ret != 0 {
            return Err(format!("musaMalloc failed: {} (requested {} bytes)", ret, bytes).into());
        }
        Ok(CudaSlice::new(ptr as u64, len))
    }

    pub fn alloc_zeros<T: DeviceRepr + ValidAsZeroBits>(&self, len: usize) -> Result<CudaSlice<T>, Box<dyn std::error::Error>> {
        let bytes = len * std::mem::size_of::<T>();
        let mut ptr: *mut c_void = std::ptr::null_mut();
        unsafe {
            let ret = musaMalloc(&mut ptr, bytes);
            if ret != 0 {
                return Err(format!("musaMalloc failed: {} (requested {} bytes)", ret, bytes).into());
            }
            let ret = musaMemset(ptr, 0, bytes);
            if ret != 0 {
                return Err(format!("musaMemset failed: {}", ret).into());
            }
        }
        Ok(CudaSlice::new(ptr as u64, len))
    }

    pub fn htod_copy<T: DeviceRepr>(&self, src: Vec<T>) -> Result<CudaSlice<T>, Box<dyn std::error::Error>> {
        let len = src.len();
        let bytes = len * std::mem::size_of::<T>();
        let mut ptr: *mut c_void = std::ptr::null_mut();
        unsafe {
            let ret = musaMalloc(&mut ptr, bytes);
            if ret != 0 {
                return Err(format!("musaMalloc failed: {}", ret).into());
            }
            let ret = musaMemcpy(ptr, src.as_ptr() as *const c_void, bytes, MUSA_MEMCPY_HOST_TO_DEVICE);
            if ret != 0 {
                return Err(format!("musaMemcpy H2D failed: {}", ret).into());
            }
        }
        Ok(CudaSlice::new(ptr as u64, len))
    }

    pub fn htod_sync_copy<T: DeviceRepr>(&self, src: &[T]) -> Result<CudaSlice<T>, Box<dyn std::error::Error>> {
        let len = src.len();
        let bytes = len * std::mem::size_of::<T>();
        let mut ptr: *mut c_void = std::ptr::null_mut();
        unsafe {
            let ret = musaMalloc(&mut ptr, bytes);
            if ret != 0 {
                return Err(format!("musaMalloc failed: {}", ret).into());
            }
            let ret = musaMemcpy(ptr, src.as_ptr() as *const c_void, bytes, MUSA_MEMCPY_HOST_TO_DEVICE);
            if ret != 0 {
                return Err(format!("musaMemcpy H2D failed: {}", ret).into());
            }
        }
        Ok(CudaSlice::new(ptr as u64, len))
    }

    pub fn dtoh_sync_copy<T: DeviceRepr + Clone + Default>(&self, src: &CudaSlice<T>) -> Result<Vec<T>, Box<dyn std::error::Error>> {
        let len = src.len();
        let bytes = len * std::mem::size_of::<T>();
        let mut dst = vec![T::default(); len];
        unsafe {
            let ret = musaMemcpy(dst.as_mut_ptr() as *mut c_void, src.ptr as *const c_void, bytes, MUSA_MEMCPY_DEVICE_TO_HOST);
            if ret != 0 {
                return Err(format!("musaMemcpy D2H failed: {}", ret).into());
            }
        }
        Ok(dst)
    }

    pub fn synchronize(&self) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            let ret = musaDeviceSynchronize();
            if ret != 0 {
                return Err(format!("musaDeviceSynchronize failed: {}", ret).into());
            }
        }
        Ok(())
    }

    pub fn fork_default_stream(&self) -> Result<CudaStream, Box<dyn std::error::Error>> {
        let mut stream_ptr: *mut c_void = std::ptr::null_mut();
        unsafe {
            let ret = musaStreamCreate(&mut stream_ptr);
            if ret != 0 {
                return Err(format!("musaStreamCreate failed: {}", ret).into());
            }
        }
        Ok(CudaStream { stream: stream_ptr as usize })
    }

    pub fn wait_for(&self, stream: &CudaStream) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            let ret = musaStreamSynchronize(stream.stream as *mut c_void);
            if ret != 0 {
                return Err(format!("musaStreamSynchronize failed: {}", ret).into());
            }
        }
        Ok(())
    }

    pub fn htod_sync_copy_into<T: DeviceRepr, D: MusaDevicePtr>(&self, src: &[T], dst: &mut D) -> Result<(), Box<dyn std::error::Error>> {
        let bytes = src.len() * std::mem::size_of::<T>();
        unsafe {
            let ret = musaMemcpy(dst.raw_ptr() as *mut c_void, src.as_ptr() as *const c_void, bytes, MUSA_MEMCPY_HOST_TO_DEVICE);
            if ret != 0 {
                return Err(format!("musaMemcpy H2D failed: {}", ret).into());
            }
        }
        Ok(())
    }
}

pub trait MusaDevicePtr {
    fn raw_ptr(&self) -> u64;
}

impl<T> MusaDevicePtr for CudaSlice<T> {
    fn raw_ptr(&self) -> u64 { self.ptr }
}

impl<T> MusaDevicePtr for CudaSliceMut<'_, T> {
    fn raw_ptr(&self) -> u64 { self.ptr }
}
