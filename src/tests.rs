#[cfg(test)]
mod tests {
    use crate::decompressor::decompress_file;
    use crate::prelude::*;

    // Zone directory path
    const ZONE_PATH: &str = r"C:\Users\m1zu\Desktop\bo3_alpha_stuff\zone";

    // Extract ff
    #[test]
    fn test_extract_ff() {
        let file_name = "core_all.ff";
        let file_path = Path::new(ZONE_PATH).join(file_name);

        decompress_file(file_path);
    }

    // Extract encrypted ff
    #[test]
    fn test_extract_encrypted_ff() {
        let file_name = "mp_common.ff";
        let file_path = Path::new(ZONE_PATH).join(file_name);

        decompress_file(file_path);
    }
}
