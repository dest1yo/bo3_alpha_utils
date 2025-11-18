#[cfg(test)]
mod tests {
    use crate::decompressor::decompress_file;
    use crate::prelude::*;

    // Zone directory path
    const ZONE_PATH: &str = r"C:\Users\m1zu\Desktop\bo3_alpha_stuff\zone";

    // Decompress single file
    #[test]
    fn test_decompress_file() {
        let file_name = "core_all.ff";
        let file_path = Path::new(ZONE_PATH).join(file_name);

        decompress_file(file_path);
    }
}
