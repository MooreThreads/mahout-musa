use super::ptr::{DevicePtr, DevicePtrMut};
use super::traits::DeviceSlice;
use std::ffi::c_void;

pub struct CudaSlice<T> {
    pub(crate) ptr: u64,
    pub(crate) len: usize,
    _marker: std::marker::PhantomData<T>,
}

unsafe extern "C" {
    fn musaFree(devPtr: *mut c_void) -> i32;
}

impl<T> CudaSlice<T> {
    pub fn new(ptr: u64, len: usize) -> Self {
        Self { ptr, len, _marker: std::marker::PhantomData }
    }

    pub fn device_ptr(&self) -> DevicePtr<T> {
        DevicePtr::new(self.ptr)
    }

    pub fn device_ptr_mut(&mut self) -> DevicePtrMut<T> {
        DevicePtrMut::new(self.ptr)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn slice_mut(&mut self, range: std::ops::Range<usize>) -> CudaSliceMut<'_, T> {
        let byte_offset = range.start * std::mem::size_of::<T>();
        CudaSliceMut {
            ptr: self.ptr + byte_offset as u64,
            len: range.end - range.start,
            _marker: std::marker::PhantomData,
        }
    }
}

pub struct CudaSliceMut<'a, T> {
    pub(crate) ptr: u64,
    pub(crate) len: usize,
    _marker: std::marker::PhantomData<&'a mut T>,
}

impl<T> CudaSliceMut<'_, T> {
    pub fn device_ptr_mut(&mut self) -> DevicePtrMut<T> {
        DevicePtrMut::new(self.ptr)
    }
}

impl<T> DeviceSlice<T> for CudaSlice<T> {
    fn len(&self) -> usize {
        self.len
    }
}

impl<T> Drop for CudaSlice<T> {
    fn drop(&mut self) {
        if self.ptr != 0 {
            unsafe {
                let ret = musaFree(self.ptr as *mut c_void);
                if ret != 0 {
                    eprintln!("Warning: musaFree failed with error code {}", ret);
                }
            }
        }
    }
}

unsafe impl<T: Send> Send for CudaSlice<T> {}
unsafe impl<T: Sync> Sync for CudaSlice<T> {}
