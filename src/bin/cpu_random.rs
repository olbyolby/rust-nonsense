

fn illicit_uninit_read(data: &MaybeUninit<u32>) -> u32 {
    let result;

    // Safety: `&data` is 4 bytes, well-aligned, and valid for reading, as it is a `&T`
    unsafe {
        asm!(
            "mov {tmp:e}, [{x}]", // Assembly has no concept of "uninitalized memory", so this is a perfectly valid read
            x = in(reg) data,
            tmp = out(reg) result, // The content of `tmp` is initalized by definition, as there is no such thing as an uninitalized register.
        );
    };

    result
}

use std::{arch::asm, mem::MaybeUninit, num::NonZero};
#[derive(Clone, Copy)]
pub struct HardwareRandom(());
impl HardwareRandom {
    pub fn check() -> Option<HardwareRandom> {
        let supported: u64;
        unsafe {
            asm!(
                "push rbx", // Don't blow up the stack
                "push rcx",
                "push rdx",
                "push rsi",
                "mov sil, 0", // Initialize the result to false
                
                // Check for cpuid support up to leaf 7
                "mov eax, 0", 
                "cpuid",
                "cmp eax, 7",
                "jb 20f",

                // Check for rdrand support
                "mov eax, 1",
                "cpuid",
                "test ecx, 0x40000000",
                "jz 20f",

                // Check for rdseed support
                "mov eax, 7",
                "mov ecx, 0",
                "cpuid",
                "test ebx, 0x40000",
                "sete sil", // Set result 

                // Unblow the stack, copy result to al/rax
                "20:",
                "mov al, sil",
                "pop rsi",
                "pop rdx",
                "pop rcx",
                "pop rbx",
                out("rax") supported,
            );
        };

        // Ridiculous paranoia to prevent an actual check on the last 8 bits of it.
        // They were just init'd by asm, after all, why waste, like, 2 clock cycles or something, on it?
        let supported: bool = unsafe {
            std::mem::transmute(supported as u8)
        };

        match supported {
            true => Some(HardwareRandom(())),
            false => None
        }
    }
    pub fn random(self) -> NonZero<u64> {
        let rand;

        unsafe {
            asm!(
                "mov {c}, 0",
                "20: ",
                "inc {c}",
                "cmp {c}, 11", // Intel's docs recomend retrying 10 times, states if that fails, it's likely a CPU issue
                "jne 21f",
                "ud2", // A CPU issue is, notably, not *my* issue. Violently explode
                "21:",
                "rdrand {rand}", // Try to get random number
                "jnc 20b",
                rand = out(reg) rand,
                c = out(reg) _,
            );

            // Intel's docs state a successful random number is non-zero
            NonZero::<u64>::new_unchecked(rand)
        }

    }
    pub fn seed(self) -> Option<NonZero<u64>> {
        let rand;

        unsafe {
            asm!(
                "rdseed {rand}",
                rand = out(reg) rand
            );

            // Intel's docs state a successful random number is non-zero
            NonZero::new(rand)
        }
    }
}

fn main() {
    if let Some(random) = HardwareRandom::check() {
        println!("Your CPU supports `rdrand` and `rdseed`!");

        println!("...unless, of course, you see an illegal instruction after this. Or your `rdrand` is borked and failed 10 times.");
        println!("Some random numbers: {} {} {} {} {}", random.random(), random.random(), random.random(), random.random(), random.random());
        println!("Some random seeds(None = instruction failed): {:?} {:?} {:?}", random.seed(), random.seed(), random.seed())
    } else {
        println!("Your CPU doesn't support `rdrand` and `rdseed`. ):")
    }

    let x = MaybeUninit::uninit();
    let y = illicit_uninit_read(&x);
    println!("Here's some uninitalized data, well we're at it: {}", y);
}