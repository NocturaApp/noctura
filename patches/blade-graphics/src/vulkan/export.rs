//! Noctura patch: a 2D texture whose memory OpenGL can import
//! (GL_EXT_memory_object_fd), so another API can draw into a texture that blade
//! samples. Unlike `create_texture` with `external`, this returns `None` instead of
//! panicking when the driver can't do it, and it reports the allocation size and the
//! device UUID, both of which the OpenGL side needs.

use ash::vk;

/// A texture created by `Context::create_exported_texture`.
#[derive(Clone, Copy, Debug)]
pub struct ExportedTexture {
    pub texture: super::Texture,
    /// The image's own (dedicated) memory, freed by `destroy_exported_texture`.
    memory: vk::DeviceMemory,
    /// Opaque file descriptor of the memory. The importer takes ownership of it.
    pub fd: i32,
    /// Size of the memory in bytes, as `glImportMemoryFdEXT` wants it.
    pub size: u64,
    /// UUID of the physical device, to match against `GL_DEVICE_UUID_EXT`.
    pub device_uuid: [u8; 16],
}

impl super::Context {
    pub fn create_exported_texture(
        &self,
        name: &str,
        format: crate::TextureFormat,
        size: crate::Extent,
        usage: crate::TextureUsage,
    ) -> Option<ExportedTexture> {
        let fd_device = self.device.external_memory.as_ref()?;
        let handle_type = vk::ExternalMemoryHandleTypeFlags::OPAQUE_FD;
        let mut external = vk::ExternalMemoryImageCreateInfo {
            handle_types: handle_type,
            ..Default::default()
        };
        let info = vk::ImageCreateInfo {
            image_type: vk::ImageType::TYPE_2D,
            format: super::map_texture_format(format),
            extent: super::map_extent_3d(&size),
            mip_levels: 1,
            array_layers: 1,
            samples: vk::SampleCountFlags::TYPE_1,
            tiling: vk::ImageTiling::OPTIMAL,
            usage: super::resource::map_texture_usage(usage, format.aspects()),
            sharing_mode: vk::SharingMode::EXCLUSIVE,
            ..Default::default()
        }
        .push_next(&mut external);
        let core = &self.device.core;
        let raw = unsafe { core.create_image(&info, None) }.ok()?;
        let requirements = unsafe { core.get_image_memory_requirements(raw) };
        let Some(memory) = self.allocate_exported(raw, requirements, handle_type) else {
            unsafe { core.destroy_image(raw, None) };
            return None;
        };
        let get_fd = vk::MemoryGetFdInfoKHR {
            memory,
            handle_type,
            ..Default::default()
        };
        let bound = unsafe { core.bind_image_memory(raw, memory, 0) };
        let fd = unsafe { fd_device.get_memory_fd(&get_fd) };
        let (Ok(()), Ok(fd)) = (bound, fd) else {
            unsafe {
                core.destroy_image(raw, None);
                core.free_memory(memory, None);
            }
            return None;
        };
        if !name.is_empty() {
            self.set_object_name(raw, name);
        }
        let texture = super::Texture {
            raw,
            // Not from the allocator: `destroy_texture` must not be used on it.
            memory_handle: !0,
            target_size: [size.width as u16, size.height as u16],
            format,
            external: None,
        };
        Some(ExportedTexture {
            texture,
            memory,
            fd,
            size: requirements.size,
            device_uuid: self.device_uuid(),
        })
    }

    pub fn destroy_exported_texture(&self, exported: ExportedTexture) {
        unsafe {
            self.device.core.destroy_image(exported.texture.raw, None);
            self.device.core.free_memory(exported.memory, None);
        }
    }

    /// Dedicated, device-local memory that can be exported as an opaque fd.
    fn allocate_exported(
        &self,
        image: vk::Image,
        requirements: vk::MemoryRequirements,
        handle_type: vk::ExternalMemoryHandleTypeFlags,
    ) -> Option<vk::DeviceMemory> {
        let properties = unsafe {
            self.instance
                .core
                .get_physical_device_memory_properties(self.physical_device)
        };
        let mut memory_type_index = None;
        for index in 0..properties.memory_type_count {
            let allowed = requirements.memory_type_bits & (1 << index) != 0;
            let flags = properties.memory_types[index as usize].property_flags;
            if allowed && flags.contains(vk::MemoryPropertyFlags::DEVICE_LOCAL) {
                memory_type_index = Some(index);
                break;
            }
        }
        let mut export = vk::ExportMemoryAllocateInfo {
            handle_types: handle_type,
            ..Default::default()
        };
        let mut dedicated = vk::MemoryDedicatedAllocateInfo {
            image,
            ..Default::default()
        };
        let info = vk::MemoryAllocateInfo {
            allocation_size: requirements.size,
            memory_type_index: memory_type_index?,
            ..Default::default()
        }
        .push_next(&mut export)
        .push_next(&mut dedicated);
        unsafe { self.device.core.allocate_memory(&info, None) }.ok()
    }

    fn device_uuid(&self) -> [u8; 16] {
        let mut id = vk::PhysicalDeviceIDProperties::default();
        let mut properties = vk::PhysicalDeviceProperties2::default().push_next(&mut id);
        unsafe {
            self.instance
                .get_physical_device_properties2
                .get_physical_device_properties2(self.physical_device, &mut properties)
        };
        id.device_uuid
    }
}
