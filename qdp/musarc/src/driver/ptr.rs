#[derive(Debug, Clone, Copy)]
pub struct DevicePtr<T> {
    ptr: u64,
    _marker: std::marker::PhantomData<T>,
}

impl<T> DevicePtr<T> {
    pub fn new(ptr: u64) -> Self {
        Self { ptr, _marker: std::marker::PhantomData }
    }
}

impl<T> std::ops::Deref for DevicePtr<T> {
    type Target = u64;
    fn deref(&self) -> &u64 {
        &self.ptr
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DevicePtrMut<T> {
    ptr: u64,
    _marker: std::marker::PhantomData<T>,
}

impl<T> DevicePtrMut<T> {
    pub fn new(ptr: u64) -> Self {
        Self { ptr, _marker: std::marker::PhantomData }
    }
}

impl<T> std::ops::Deref for DevicePtrMut<T> {
    type Target = u64;
    fn deref(&self) -> &u64 {
        &self.ptr
    }
}
