# Methods of the functions of `batch`

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## batch_kernel

Name of the kernel that the batch functions use: "neon", "avx2" or "scalar".

Steps: with the feature simd and a CPU that supports it, the name of the vector kernel for the target; else "scalar". No result of any function depends on it.

Source: a simple helper; no source.

## force_scalar_for_current_thread

Makes the batch functions of the current thread use the scalar kernel (true) or the best kernel again (false). A test helper; hidden in the documentation.

Steps: stores the flag in a thread-local cell that the kernel choice reads; with the feature `std` only. No result of any function depends on it.

Source: a simple helper; no source.
