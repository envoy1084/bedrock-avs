use std::collections::HashMap;

use risc0_build::{embed_methods_with_options, GuestOptionsBuilder};
// use risc0_build_ethereum::generate_solidity_files;

// const SOLIDITY_IMAGE_ID_PATH: &str = "../../contracts/src/ImageID.sol";
// const SOLIDITY_ELF_PATH: &str = "../../contracts/src/Elf.sol";

fn main() {
    let builder = GuestOptionsBuilder::default();

    let guest_options = builder.build().unwrap();

    let mut guests_map = HashMap::new();
    guests_map.insert("guest", guest_options);

    let _guests = embed_methods_with_options(guests_map);

    // let solidity_opts = risc0_build_ethereum::Options::default()
    //     .with_image_id_sol_path(SOLIDITY_IMAGE_ID_PATH)
    //     .with_elf_sol_path(SOLIDITY_ELF_PATH);

    // generate_solidity_files(guests.as_slice(), &solidity_opts).unwrap();
}
