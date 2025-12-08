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
    pub builder: [u8; 32],
    pub size: u64,
    pub external_size: u64,
    pub block_size: [u64; 9],
    pub fastfile_name: [u8; 64],
    pub signature: [u8; 256],
    pub aes_iv: [u8; 16],
}

impl XFile {
    // Update the AES IV for the next block by the size of last block
    pub fn update_aes_iv(&mut self, block_size: u64) {
        // Increment the first u64 of the IV by the block size (little-endian)
        let mut first_u64 = u64::from_le_bytes(self.aes_iv[0..8].try_into().unwrap());
        first_u64 = first_u64.wrapping_add(block_size);

        self.aes_iv[0..8].copy_from_slice(&first_u64.to_le_bytes());
    }

    pub fn fastfile_name(&self) -> String {
        let bytes = &self.fastfile_name;

        // Find the first null byte to determine the string length
        let len = bytes.iter().position(|&x| x == 0).unwrap_or(bytes.len());

        String::from_utf8_lossy(&bytes[..len]).to_string()
    }
}
