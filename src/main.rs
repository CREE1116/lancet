use std::process::ExitCode;

#[cfg(all(target_env = "musl", target_pointer_width = "64"))]
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

// tree-sitter's C code allocates through libc, and musl's malloc is slow under many
// threads: `lancet ast` on 4 threads took 1.8x (x86_64) and 3.3x (aarch64) as long
// as ast-grep's glibc build. Give it mimalloc too (symbols from libmimalloc-sys).
#[cfg(all(target_env = "musl", target_pointer_width = "64", feature = "ast"))]
fn use_mimalloc_for_tree_sitter() {
    use std::ffi::c_void;
    extern "C" {
        fn mi_malloc(size: usize) -> *mut c_void;
        fn mi_calloc(count: usize, size: usize) -> *mut c_void;
        fn mi_realloc(p: *mut c_void, size: usize) -> *mut c_void;
        fn mi_free(p: *mut c_void);
    }
    // Safety: runs first in main, before any tree-sitter object exists, so nothing
    // allocated by libc is ever freed by mimalloc.
    unsafe {
        tree_sitter::set_allocator(Some(tree_sitter::Allocator {
            malloc: mi_malloc,
            calloc: mi_calloc,
            realloc: mi_realloc,
            free: mi_free,
        }));
    }
}

fn main() -> ExitCode {
    #[cfg(all(target_env = "musl", target_pointer_width = "64", feature = "ast"))]
    use_mimalloc_for_tree_sitter();
    lancet::cli::run_process()
}
