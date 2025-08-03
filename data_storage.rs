use flate2::{
    write::ZlibEncoder,
    read::ZlibDecoder,
    Compression
};
use std::io::prelude::*;
use std::fs;
use std::path::Path;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CompressedBlock {
    pub original_hash: String,
    pub compressed_data: Vec<u8>,
}

impl CompressedBlock {
    pub fn new(block: &crate::Block) -> Result<Self, Box<dyn std::error::Error>> {
        let serialized_block = serde_json::to_vec(block)?;
        let mut e = ZlibEncoder::new(Vec::new(), Compression::best());
        e.write_all(&serialized_block)?;
        let compressed_data = e.finish()?;

        Ok(CompressedBlock {
            original_hash: block.hash.clone(),
            compressed_data,
        })
    }

    pub fn decompress(&self) -> Result<crate::Block, Box<dyn std::error::Error>> {
        let mut d = ZlibDecoder::new(&self.compressed_data[..]);
        let mut decompressed_data = Vec::new();
        d.read_to_end(&mut decompressed_data)?;
        let block: crate::Block = serde_json::from_slice(&decompressed_data)?;
        Ok(block)
    }
}

pub fn store_compressed_block(block: &crate::Block, storage_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let compressed_block = CompressedBlock::new(block)?;
    let file_name = format!("{}.sierpinski_block", block.hash);
    let full_path = storage_path.join(file_name);
    fs::write(full_path, serde_json::to_vec(&compressed_block)?)?;
    Ok(())
}

pub fn load_compressed_block(block_hash: &str, storage_path: &Path) -> Result<crate::Block, Box<dyn std::error::Error>> {
    let file_name = format!("{}.sierpinski_block", block_hash);
    let full_path = storage_path.join(file_name);
    let compressed_data = fs::read(full_path)?;
    let compressed_block: CompressedBlock = serde_json::from_slice(&compressed_data)?;
    compressed_block.decompress()
}

