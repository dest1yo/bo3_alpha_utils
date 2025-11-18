use crate::prelude::*;
use crate::structs::XFile;

// use aes::{Aes256, cipher::StreamCipher};
// use ctr::{Ctr128LE, cipher::KeyIvInit};
use libz_rs_sys::*;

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

impl ops::Deref for SafeZStream {
    type Target = z_stream;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl ops::DerefMut for SafeZStream {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

pub struct ZlibDecompressor {
    /// Zlib stream
    pub stream: SafeZStream,

    // Test
    pub read_offset: usize,
}

impl ZlibDecompressor {
    pub fn new() -> Self {
        Self {
            stream: SafeZStream::new(),
            read_offset: 0,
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
                    eprintln!("total_in: {}", stream.total_in);
                    eprintln!("avail_in: {}", stream.avail_in);
                    eprintln!("avail_out: {}", stream.avail_out);

                    panic!("inflate failed");

                    break;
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

                    break;
                }
            }
        }

        // println!(
        //     "avail_in={}, avail_out={}, total_in={}, total_out={}, ",
        //     stream.avail_in, stream.avail_out, stream.total_in, stream.total_out
        // );

        let result_size = stream.total_out as usize;

        // All compressed blocks have been decompressed
        if ended {
            unsafe { inflateReset(stream) };
        }

        result_size
    }
}

// const FF_KEY: [u8; 32] = [
//     0x2c, 0xa0, 0x5c, 0x8c, 0x0b, 0x4b, 0x16, 0xda, 0xe1, 0x19, 0x0a, 0x97, 0x64, 0xfd, 0xc6, 0x40,
//     0xdd, 0x8c, 0x5d, 0xb1, 0x9e, 0xe3, 0x20, 0x40, 0xe0, 0x22, 0x7c, 0x28, 0xaf, 0x93, 0x9b, 0x2c,
// ];

const OUTPUT_DIR: &str = "output";

pub fn decompress_file<P: AsRef<Path>>(path: P) {
    let path = path.as_ref();

    println!("Decompressing: `{}`", path.display());

    let file = File::open(path).unwrap();
    let mut reader = BufReader::new(file);

    let ff_header = reader.read_struct::<XFile>().unwrap();
    let output_size = ff_header.size as usize;

    if output_size == 0 {
        eprintln!("File has invalid decompressed size, skipped.");
        return;
    }

    let mut output = vec![0u8; output_size];

    // let mut crypt_cipher = if ff_header.encrypted != 0 {
    //     let cipher = Ctr128LE::<Aes256>::new_from_slices(&FF_KEY, &ff_header.aes_iv)
    //         .expect("Invalid key or IV length");
    //
    //     Some(cipher)
    // } else {
    //     None
    // };

    let mut worker = ZlibDecompressor::new();
    worker.init();

    let mut offset: usize = 0;

    while reader.remaining_size().unwrap() >= 4 {
        let block_size = reader.read_struct::<u32>().unwrap();

        if block_size == 0 {
            break;
        }

        let block_data = reader.read_array::<u8>(block_size as usize).unwrap();

        // if let Some(cipher) = &mut crypt_cipher {
        //     cipher.apply_keystream(&mut block_data);
        // }

        let result_size = worker.decompress(&block_data, &mut output[offset..]);
        offset += result_size;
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
