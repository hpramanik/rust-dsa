use std::fs::File;
/// Memory-Mapped I/O Concepts - Using std::fs
use std::io::{Read, Write};

fn memory_mapped_concept() -> std::io::Result<()> {
    // Write data
    {
        let mut file = File::create("/tmp/mmap_test.bin")?;
        file.write_all(&[1, 2, 3, 4, 5])?;
    }

    // Read data
    let mut file = File::open("/tmp/mmap_test.bin")?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;

    println!("Read: {:?}", buf);
    Ok(())
}

fn main() {
    memory_mapped_concept().expect("File operation failed");
}
