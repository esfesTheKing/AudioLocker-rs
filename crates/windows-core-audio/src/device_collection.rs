use windows::Win32::Media::Audio::IMMDeviceCollection;

use crate::Device;

pub struct DeviceCollection(IMMDeviceCollection);

pub struct DeviceCollectionIterator<'a> {
    collection: &'a DeviceCollection,
    index: u32,
    length: u32,
}

impl DeviceCollection {
    pub const fn new(collection: IMMDeviceCollection) -> Self {
        Self(collection)
    }

    pub fn len(&self) -> windows_core::Result<u32> {
        unsafe { self.0.GetCount() }
    }

    pub fn iter(&self) -> windows_core::Result<DeviceCollectionIterator<'_>> {
        let iterator = DeviceCollectionIterator {
            collection: self,
            index: 0,
            length: self.len()?,
        };

        Ok(iterator)
    }
}

impl Iterator for DeviceCollectionIterator<'_> {
    type Item = Device;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.length {
            return None;
        }

        unsafe {
            let session = self.collection.0.Item(self.index).and_then(Device::new).ok();

            self.index += 1;

            session
        }
    }
}
