/// Instrucción BPF clásica (`struct sock_filter`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SockFilter {
    pub code: u16,
    pub jt: u8,
    pub jf: u8,
    pub k: u32,
}

const BPF_LD_W_ABS: u16 = 0x20;
const BPF_JMP_JEQ_K: u16 = 0x15;
const BPF_RET_K: u16 = 0x06;

const SECCOMP_RET_ALLOW: u32 = 0x7fff_0000;
const SECCOMP_RET_ERRNO_EPERM: u32 = 0x0005_0001;

/// Syscalls de alto riesgo bloqueadas por defecto (x86_64).
pub fn blocked_syscalls_x86_64() -> &'static [u32] {
    &[
        169, // reboot
        246, // kexec_load
        167, // swapon
        168, // swapoff
        175, // init_module
        313, // finit_module
        176, // delete_module
        101, // ptrace
        163, // acct
        164, // settimeofday
        321, // bpf
    ]
}

/// Perfil relajado: permite `ptrace` y `bpf` para observabilidad/debugging.
pub fn blocked_syscalls_relaxed_x86_64() -> &'static [u32] {
    &[
        169, // reboot
        246, // kexec_load
        167, // swapon
        168, // swapoff
        175, // init_module
        313, // finit_module
        176, // delete_module
    ]
}

/// Construye el programa BPF seccomp que deniega con EPERM las syscalls bloqueadas y permite el resto.
pub fn build_seccomp_bpf_program(blocked: &[u32]) -> Vec<SockFilter> {
    let mut prog = Vec::with_capacity(blocked.len() + 3);
    // Cargar nr de syscall (offset 0 de seccomp_data)
    prog.push(SockFilter {
        code: BPF_LD_W_ABS,
        jt: 0,
        jf: 0,
        k: 0,
    });

    let total = blocked.len();
    for (idx, &nr) in blocked.iter().enumerate() {
        let jump_to_deny = (total - idx) as u8;
        prog.push(SockFilter {
            code: BPF_JMP_JEQ_K,
            jt: jump_to_deny,
            jf: 0,
            k: nr,
        });
    }

    // Default: ALLOW
    prog.push(SockFilter {
        code: BPF_RET_K,
        jt: 0,
        jf: 0,
        k: SECCOMP_RET_ALLOW,
    });

    // Deny: ERRNO(EPERM)
    prog.push(SockFilter {
        code: BPF_RET_K,
        jt: 0,
        jf: 0,
        k: SECCOMP_RET_ERRNO_EPERM,
    });

    prog
}

#[cfg(target_os = "linux")]
pub fn apply_seccomp_profile(profile: &str) -> Result<(), String> {
    #[repr(C)]
    struct SockFprog {
        len: u16,
        filter: *const SockFilter,
    }

    let blocked = if profile == "relaxed" {
        blocked_syscalls_relaxed_x86_64()
    } else {
        blocked_syscalls_x86_64()
    };
    let filters = build_seccomp_bpf_program(blocked);
    let prog = SockFprog {
        len: filters.len() as u16,
        filter: filters.as_ptr(),
    };

    unsafe {
        if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
            return Err("prctl(PR_SET_NO_NEW_PRIVS) failed".to_string());
        }
        if libc::prctl(
            libc::PR_SET_SECCOMP,
            libc::SECCOMP_MODE_FILTER,
            &prog as *const SockFprog,
        ) != 0
        {
            return Err("prctl(PR_SET_SECCOMP) failed".to_string());
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn apply_default_seccomp_filter() -> Result<(), String> {
    apply_seccomp_profile("default")
}
