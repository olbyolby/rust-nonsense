# Rust Nonsense

This repo is a general dumping ground for experimental ideas and random concepts I have had for things to do using Rust.
The main thing you'll find here is me testing out OS features like userfaultfd or trying my hand at writing specialized types like StackArc and working with unsafe code.
The contents here might be interesting to people for inspiration or curiosity, but, while I try to make things as safe as possible, nothing should be considered "safe", much less "production ready".

## Contents

| Binary | Description |
| ------ | ----------- |
| arbitrary | A zero-allocation buffer for storing arbitrary types, handling drop and clone |
| safe_unsafe_meme | In entirely "safe" code, cause memory corruption by writing to /proc/self/mem! |
| safe_unsafe | safe_unsafe_meme but with explanations and an actually safe version |
| stack_arc | An atomically reference counted type stored entirely on the stack, blocking until the last reference is dropped |
| stack_leak | Leak a local reference into a &'static reference by creating a function that never returns, preventing the reference from being invalidated |
| userfault | Lazily read IO by using Linux's userfaultfd to do the IO only when the memory is actually read |
| cpu_random | No-dependency random number generation through the power of inline x86 assembly. Because I know how to write x86 assembly. :3 |
| alloca | A pure-Rust(as in, no C or C++ code) implementation of `alloca()` using inline assembly, for Windows and Linux. |
| address_io | Technically, there's no reason you can't send and recieve memory addresses over IO. |