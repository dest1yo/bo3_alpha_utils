#[cfg(target_os = "windows")]
fn main() {
    use embed_manifest::{
        embed_manifest,
        manifest::{ActiveCodePage, DpiAwareness, ExecutionLevel, HeapType, Setting},
        new_manifest,
    };

    // Manifest
    embed_manifest(
        new_manifest("exe.manifest")
            .active_code_page(ActiveCodePage::Utf8)
            .dpi_awareness(DpiAwareness::PerMonitorV2)
            .heap_type(HeapType::SegmentHeap)
            .long_path_aware(Setting::Enabled)
            .requested_execution_level(ExecutionLevel::AsInvoker)
            .ui_access(false),
    )
    .expect("unable to embed manifest file");

    // Resource
    winresource::WindowsResource::new()
        /*.set_icon("res/exe.ico")*/
        .set_language(0x0409)
        .set("CompanyName", "dest1yo")
        .set("LegalCopyright", "© 2025 dest1yo")
        .compile()
        .expect("unable to compile Windows resource");

    gen_ff_keys_rs();

    println!("cargo:rerun-if-changed=build.rs");
}

#[cfg(not(target_os = "windows"))]
fn main() {}

fn gen_ff_keys_rs() {
    use base64::{Engine, engine::general_purpose};
    use std::env;
    use std::fs::File;
    use std::io::{BufWriter, Write};
    use std::path::Path;

    const KEYS_PATH: &str = "data/keys.txt";

    println!("cargo:rerun-if-changed={}", KEYS_PATH);

    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("codegen.rs");
    let mut file = BufWriter::new(File::create(&path).unwrap());

    // Create PHF Map builder
    // Key(&str), Value(&[u8])
    let mut map = phf_codegen::Map::new();

    // Read keys from CSV
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_path(KEYS_PATH)
        .expect("unable to read CSV");

    // Iterate through key records
    for result in rdr.records() {
        let record = result.expect("unable to read record");
        let filename = &record[0];
        let base64_str = &record[1];

        // Decode key base64 string to bytes
        let decoded_bytes = general_purpose::STANDARD
            .decode(base64_str)
            .expect("unable to decode base64 string");

        // Format value as code
        let value_code = format!("&{:?}", decoded_bytes);

        // Insert into PHF Map
        map.entry(filename.to_string(), &value_code);
    }

    // Write the PHF Map to the output file
    write!(
        &mut file,
        "static FF_KEYS_MAP: phf::Map<&'static str, &'static [u8]> = {};\n",
        map.build()
    )
    .unwrap();
}
