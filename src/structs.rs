// use crate::prelude::*;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct XFile {
    pub magic: [u8; 8],
    pub version: u32,
    pub server: u8,
    pub compression: u8,
    pub platform: u8,
    pub encrypted: u8,
    pub timestamp: u64,
    pub changelist: u32,
    pub archive_checksum: [u32; 4],
    pub builder: [i8; 32],
    pub size: u64,
    pub external_size: u64,
    pub block_size: [u64; 9],
    pub fastfile_name: [i8; 64],
    pub signature: [u8; 256],
    pub aes_iv: [u8; 16],
}
