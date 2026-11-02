use std::io::{Seek, Write};
use std::fs::OpenOptions;

fn main() {
    let some_data = "Memory safety is important to ensure your Rust code does not exhibit undefined behavior or memory corruption.";

    // /proc/self/mem is a special Linux file that allows access to a process's memory through a file descriptor
    // Also ignores write permissions, thus allowing writing to read only or even executable memory, real fun stuff
    let mut file = OpenOptions::new().write(true).open("/proc/self/mem").unwrap();

    // Illicitly seek to the address of the string, then write to it
    file.seek(std::io::SeekFrom::Start(some_data.as_ptr().addr() as u64)).unwrap();
    file.write(b"WHERE'S YOUR MEMORY-SAFETY GOD NOW, RUST?").unwrap(); // Undefined behavior

    // In theory, Rust can optimize some_data directly into this println!, since Rust doesn't change it and it's "immutable", but hopefully not.
    // Otherwise, this will show memory corruption! :>
    println!("{}", some_data);

    // The actually safe version of this same thing
    actually_safe();
}




fn actually_safe() {
    // Must be &mut and not &, otherwise some_data may be placed in read only memory, so we must make a copy
    // Technically, /proc/self/mem CAN write to read only memory, but that is certainly undefined behavior
    let some_data: Box<str> = Box::from("This is possibly technically a safe way to use /proc/self/mem, if you wanted to, for some reason.");
    let some_data = Box::leak(some_data);

    // Get the file descriptor for our own memory
    let mut file = OpenOptions::new().write(true).open("/proc/self/mem").unwrap();

    // Put some_data behind a pointer
    let length = some_data.len();
    let some_data = some_data.as_mut_ptr();

    // Safety: I think this is safe because the write was done with exposed provenance, which would allow the seek position to be cast back into a pointer and written to safely,
    // and writing to /proc/self/mem is semantically equivalent to writing to a pointer at the seek position.
    file.seek(std::io::SeekFrom::Start(some_data.expose_provenance() as u64)).unwrap();
    file.write(b"I have now written to your memory :>  |").unwrap();

    // Safety: Since this pointer is no longer used anywhere except in some_data, we have exclusive access to it
    // Additionally, the string's length hasn't changed, and was written is valid utf8, so the string still is.
    let some_data = unsafe {
        str::from_utf8_unchecked_mut(std::slice::from_raw_parts_mut(some_data, length))
    };

    // Now print the modified string
    println!("{}", some_data);
}