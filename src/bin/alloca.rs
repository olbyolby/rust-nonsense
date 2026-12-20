use std::{any::Any, arch::asm, mem::MaybeUninit};



unsafe extern "C" fn invoker<F: FnOnce(&mut [MaybeUninit<T>]) -> R, T, R>(function: &mut MaybeUninit<F>, data: *mut MaybeUninit<u8>, length: usize, result: &mut MaybeUninit<Result<R, Box<dyn Any + Send>>>) {
    let (function, data) = unsafe {
        let function = function.assume_init_read();
        let data = std::slice::from_raw_parts_mut(data, length);
        
        (function, data.align_to_mut().1)
    };

    result.write(std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || function(data))));
}

#[cfg(target_arch = "x86_64")]
fn alloca<F: FnOnce(&mut [MaybeUninit<T>]) -> R, T, R>(amount: usize, function: F) -> R {
    if amount > isize::MAX.into() {
        panic!("Required allocation size exceeds isize!");
    }

    // Optimization: Don't need to allocate anything if T is a ZST
    if std::mem::size_of::<T>() == 0 {
        return unsafe {
            function(std::slice::from_raw_parts_mut(std::ptr::dangling_mut(), amount))
        }
    };

    let mut function = MaybeUninit::new(function);
    let mut result: MaybeUninit<Result<R, Box<dyn Any + Send>>> = MaybeUninit::uninit();

    let size: isize = amount.checked_mul(std::mem::size_of::<T>())
        .and_then(|amount| amount.checked_add(std::mem::align_of::<T>() - 1))
        .and_then(|amount| amount.try_into().ok())
        .expect("Required allocation size exceeds isize!");
    
    unsafe {
        #[cfg(not(windows))]
        asm!(
            "mov r9, rsp",    // Where to restore the stack to; r9 is volitile and safe to use
            "sub rsp, rdx",   // Allocate stack space for the data
            "mov rsi, rsp",   // Store the pointer to the allocated space
            "sub rsp, 8",     // Allocate space for the stack restore pointer
            "and rsp, -16",   // Align stack to 16 bytes for the functional call
            "mov [rsp], r9",  // Store the stack restore pointer
            "call {invoker}", // Call the invoker to run the colsure with our allocated space
            "mov rsp, [rsp]", // Restore the stack pointer
            in("rdi") &raw mut function,
            in("rdx") size,
            in("rcx") &raw mut result,
            invoker = sym invoker::<F, T, R>,
            clobber_abi("C")
        );
        #[cfg(windows)]
        asm!(
            "mov r10, rsp",   // Where to restore the stack to; r10 is volitile and safe to use
            "sub rsp, r8",    // Allocate stack space for the data
            "mov rdx, rsp",   // Store the pointer to the allocated space
            "sub rsp, 8",     // Allocate space for the stack restore pointer
            "and rsp, -16",   // Align stack to 16 bytes for the functional call
            "mov [rsp], r10", // Store the stack restore pointer
            "sub rsp, 32",    // Allocate shadow space
            "call {invoker}", // Call the invoker to run the colsure with our allocated space
            "add rsp, 32",    // Free shadow space
            "mov rsp, [rsp]", // Restore the stack pointer
            in("rcx") &raw mut function,
            in("r8") size,
            in("r9") &raw mut result,
            invoker = sym invoker::<F, T, R>,
            clobber_abi("C")
        );
    
        match result.assume_init() {
            Ok(result) => result,
            Err(payload) => std::panic::resume_unwind(payload)
        }
    }

}
fn main() {
    let result = alloca(16, |data: &mut [MaybeUninit<u8>]| {
        data.fill(MaybeUninit::new(0));
        let data = unsafe {
            data.assume_init_mut()
        };

        println!("{:?}", data);
        //panic!("ahh!");
        return (8, 5, 3)
    });

    println!("Got here with {result:?}!");
}