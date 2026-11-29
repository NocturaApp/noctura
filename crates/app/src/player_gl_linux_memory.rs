//! Funcțiile din GL_EXT_memory_object(_fd) pe Linux: OpenGL folosește ca textură
//! memoria unei texturi Vulkan a ferestrei, primită ca descriptor de fișier.

use std::ffi::c_int;
use std::mem::transmute;

use crate::player_gl_fns::{GlFns, Lookup, need};

pub const TEXTURE_TILING: u32 = 0x9580;
pub const DEDICATED_MEMORY_OBJECT: u32 = 0x9581;
pub const OPTIMAL_TILING: c_int = 0x9584;
pub const HANDLE_TYPE_OPAQUE_FD: u32 = 0x9586;
const NUM_DEVICE_UUIDS: u32 = 0x9596;
const DEVICE_UUID: u32 = 0x9597;

#[derive(Clone, Copy)]
pub struct MemoryFns {
    pub create_memory_objects: extern "system" fn(c_int, *mut u32),
    pub delete_memory_objects: extern "system" fn(c_int, *const u32),
    pub memory_object_parameter_iv: extern "system" fn(u32, u32, *const c_int),
    pub import_memory_fd: extern "system" fn(u32, u64, u32, c_int),
    pub tex_storage_mem_2d: extern "system" fn(u32, c_int, u32, c_int, c_int, u32, u64),
    get_unsigned_byte_i_v: extern "system" fn(u32, u32, *mut u8),
}

impl MemoryFns {
    pub fn load(lookup: Lookup) -> Option<MemoryFns> {
        // SAFETY: fiecare pointer e al funcției cu numele și semnătura de mai sus.
        unsafe {
            Some(MemoryFns {
                create_memory_objects: transmute(need(lookup, c"glCreateMemoryObjectsEXT")?),
                delete_memory_objects: transmute(need(lookup, c"glDeleteMemoryObjectsEXT")?),
                memory_object_parameter_iv: transmute(need(
                    lookup,
                    c"glMemoryObjectParameterivEXT",
                )?),
                import_memory_fd: transmute(need(lookup, c"glImportMemoryFdEXT")?),
                tex_storage_mem_2d: transmute(need(lookup, c"glTexStorageMem2DEXT")?),
                get_unsigned_byte_i_v: transmute(need(lookup, c"glGetUnsignedBytei_vEXT")?),
            })
        }
    }

    /// E OpenGL pe aceeași placă video ca fereastra? Pe un laptop cu două plăci,
    /// memoria uneia nu se poate folosi pe cealaltă.
    pub fn same_device(&self, fns: &GlFns, uuid: &[u8; 16]) -> bool {
        let mut count = 0;
        (fns.get_integer_v)(NUM_DEVICE_UUIDS, &mut count);
        for index in 0..count.max(0) as u32 {
            let mut device = [0u8; 16];
            (self.get_unsigned_byte_i_v)(DEVICE_UUID, index, device.as_mut_ptr());
            if &device == uuid {
                return true;
            }
        }
        false
    }
}
