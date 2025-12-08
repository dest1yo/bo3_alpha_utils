use crate::prelude::*;
use crate::structs::XFile;

use aes::{Aes256, cipher::StreamCipher};
use ctr::{Ctr128LE, cipher::KeyIvInit};
use libz_rs_sys::*;

include!(concat!(env!("OUT_DIR"), "/codegen.rs"));

#[derive(Default)]
pub struct SafeZStream {
    inner: z_stream,
}

impl SafeZStream {
    fn new() -> Self {
        Self {
            inner: z_stream::default(),
        }
    }
}

unsafe impl Sync for SafeZStream {}
unsafe impl Send for SafeZStream {}

pub struct ZlibDecompressor {
    /// Zlib stream
    pub stream: SafeZStream,
}

impl ZlibDecompressor {
    pub fn new() -> Self {
        Self {
            stream: SafeZStream::new(),
        }
    }

    // Init the Zlib stream
    pub fn init(&mut self) {
        self.stream.inner = z_stream::default();

        let version = zlibVersion();
        let stream_size = size_of::<z_stream>() as i32;
        let err = unsafe { inflateInit2_(&mut self.stream.inner, -15, version, stream_size) };

        assert_eq!(err, Z_OK);
    }

    // Decompress the input data into the output buffer
    pub fn decompress(&mut self, input: &[u8], output: &mut [u8]) -> usize {
        let stream = &mut self.stream.inner;

        stream.next_in = input.as_ptr();
        stream.avail_in = input.len() as _;
        stream.next_out = output.as_mut_ptr();
        stream.avail_out = output.len() as _;

        let mut ended = false;

        loop {
            // Use Z_NO_FLUSH to allow incomplete blocks
            let err = unsafe { inflate(stream, Z_NO_FLUSH) };

            match err {
                Z_OK => {
                    // println!("Z_OK");

                    // Completely output with the size we need
                    if stream.avail_out == 0 {
                        break;
                    }
                }
                Z_STREAM_END => {
                    // println!("Z_STREAM_END");

                    ended = true;

                    break;
                }
                Z_BUF_ERROR => {
                    eprintln!("Z_BUF_ERROR");

                    // There are some errors in the data buffer. This should not happen
                    eprintln!("inflate error: {}", err);

                    panic!("inflate failed");
                }
                _ => {
                    // There are some errors. This should not happen
                    let msg_ptr = stream.msg;

                    if msg_ptr.is_null() {
                        eprintln!("inflate error: {}, no message", err);
                    } else {
                        let msg = unsafe { CStr::from_ptr(stream.msg).to_str().unwrap() };
                        eprintln!("inflate error: {}, {}", err, msg);
                    }

                    panic!("inflate failed");
                }
            }
        }

        // println!(
        //     "avail_in={}, avail_out={}, total_in={}, total_out={}, ",
        //     stream.avail_in, stream.avail_out, stream.total_in, stream.total_out
        // );

        let result_size = stream.total_out as usize;

        // All blocks have been decompressed
        if ended {
            unsafe { inflateReset(stream) };
        }

        result_size
    }
}

const OUTPUT_DIR: &str = "output";

pub fn decompress_file<P: AsRef<Path>>(path: P) {
    let path = path.as_ref();

    println!("Decompressing: `{}`", path.display());

    let file = File::open(path).unwrap();
    let mut reader = BufReader::new(file);

    let mut ff_header = reader.read_struct::<XFile>().unwrap();
    let output_size = ff_header.size as usize;

    if output_size == 0 {
        eprintln!("File has invalid decompressed size, skipped.");
        return;
    }

    let mut output = vec![0u8; output_size];

    let mut worker = ZlibDecompressor::new();
    worker.init();

    let ff_name = ff_header.fastfile_name();
    let mut offset: usize = 0;

    while reader.remaining_size().unwrap() >= 4 {
        let block_size = reader.read_struct::<u32>().unwrap();

        if block_size == 0 {
            break;
        }

        let mut block_data = reader.read_array::<u8>(block_size as usize).unwrap();

        if ff_header.encrypted != 0 {
            if let Some(bytes) = FF_KEYS_MAP.get(ff_name.as_str()) {
                let mut cipher = Ctr128LE::<Aes256>::new_from_slices(bytes, &ff_header.aes_iv)
                    .expect("Invalid key or IV length");

                cipher.apply_keystream(&mut block_data);
            } else {
                eprintln!(
                    "No decryption key found for file `{}`, skipping...",
                    ff_name
                );

                return;
            }
        };

        let result_size = worker.decompress(&block_data, &mut output[offset..]);

        offset += result_size;
        ff_header.update_aes_iv(block_size as u64);
    }

    let output_path = format!(
        "{OUTPUT_DIR}/{}.dec.ff",
        path.file_stem().unwrap().to_str().unwrap()
    );

    fs::create_dir_all(OUTPUT_DIR).unwrap();

    let file = File::options()
        .write(true)
        .create(true)
        .open(output_path)
        .unwrap();

    let mut writer = BufWriter::new(file);

    writer.write_all(&output).unwrap();
}
