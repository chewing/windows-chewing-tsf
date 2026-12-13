use windows::Win32::{Foundation::MAX_PATH, System::LibraryLoader::GetModuleFileNameW};

pub(crate) struct Quirk {
    /// Application is not compatiable with our IMM32 patching
    pub skip_imm32_patch: bool,
}

impl Quirk {
    pub(crate) fn query() -> Option<Quirk> {
        let mut buffer = [0u16; MAX_PATH as usize];
        let len = unsafe { GetModuleFileNameW(None, &mut buffer[..]) as usize };
        if len == 0 {
            return None;
        }
        buffer[len - 1] = 0;
        let exe_path = String::from_utf16_lossy(&buffer[..(len as usize)]);
        if exe_path.ends_with(r"\MyAB.exe") {
            return Some(Quirk {
                skip_imm32_patch: true,
            });
        }
        None
    }
}

// ========= Floating Point Environment Normalization

/// Round to nearest double (53-bit) precision, all six x87 exceptions masked.
#[cfg(target_arch = "x86")]
const CW_RUST: u16 = 0x027F;

/// All six SSE exceptions masked, FTZ/DAZ off. The status field reads as zero,
/// so loading this also discards any sticky SSE flags we inherited.
const MXCSR_RUST: u32 = 0x1F80;

#[cfg(all(any(target_arch = "x86", target_arch = "x86_64"),))]
mod mxcsr {
    use core::arch::asm;

    #[inline]
    pub unsafe fn get() -> u32 {
        let mut mx: u32 = 0;
        unsafe {
            asm!("stmxcsr dword ptr [{p}]", p = in(reg) &mut mx,
                 options(nostack, preserves_flags));
        }
        mx
    }

    #[inline]
    pub unsafe fn set(mx: u32) {
        unsafe {
            asm!("ldmxcsr dword ptr [{p}]", p = in(reg) &mx,
                 options(nostack, preserves_flags));
        }
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
mod mxcsr {
    #[inline]
    pub unsafe fn get() -> u32 {
        0x1F80
    }
    #[inline]
    pub unsafe fn set(_mx: u32) {}
}

/// Non-waiting: safe even with an unmasked exception pending.
#[cfg(target_arch = "x86")]
#[inline]
unsafe fn fnstcw() -> u16 {
    use core::arch::asm;

    let mut cw: u16 = 0;
    unsafe {
        asm!("fnstcw word ptr [{p}]", p = in(reg) &mut cw,
             options(nostack, preserves_flags));
    }
    cw
}

/// Non-waiting. `fnstsw` *memory* form only -- `fstsw ax` waits.
#[cfg(all(target_arch = "x86", debug_assertions))]
#[inline]
unsafe fn fnstsw() -> u16 {
    use core::arch::asm;

    let mut sw: u16 = 0;
    unsafe {
        asm!("fnstsw word ptr [{p}]", p = in(reg) &mut sw,
             options(nostack, preserves_flags));
    }
    sw
}

/// The only safe way to change the control word: FNCLEX first (it clears the
/// sticky flags and ES without touching masks/PC/RC), then FLDCW. Both in one
/// block so nothing can be scheduled between them. FLDCW performs a wait, so
/// a dirty status word under an unmasking host word would otherwise fault here.
#[cfg(target_arch = "x86")]
#[inline]
unsafe fn fnclex_fldcw(cw: u16) {
    use core::arch::asm;

    unsafe {
        asm!("fnclex", "fldcw word ptr [{p}]", p = in(reg) &cw,
             options(nostack, preserves_flags));
    }
}

#[must_use = "dropping the guard restores the host's FP environment"]
pub(crate) struct FpGuard {
    #[cfg(target_arch = "x86")]
    saved_cw: u16,
    saved_mxcsr: u32,
}

impl FpGuard {
    /// `#[inline(never)]` to ensure the guard is not re-ordered by the compiler.
    #[inline(never)]
    pub(crate) fn enter() -> Self {
        unsafe {
            let saved_mxcsr = mxcsr::get();

            #[cfg(target_arch = "x86")]
            let saved_cw = {
                let cw = fnstcw();
                if cw != CW_RUST {
                    #[cfg(debug_assertions)]
                    {
                        let pending = fnstsw() & 0x003F;
                        if pending != 0 {
                            log::warn!(
                                "stale x87 flags {pending:#06x} on entry (host cw={cw:#06x})"
                            );
                        }
                    }
                    fnclex_fldcw(CW_RUST);
                }
                cw
            };

            mxcsr::set(MXCSR_RUST);

            Self {
                #[cfg(target_arch = "x86")]
                saved_cw,
                saved_mxcsr,
            }
        }
    }
}

impl Drop for FpGuard {
    #[inline(never)]
    fn drop(&mut self) {
        unsafe {
            #[cfg(target_arch = "x86")]
            {
                if self.saved_cw != CW_RUST {
                    fnclex_fldcw(self.saved_cw);
                } else {
                    fnclex_fldcw(self.saved_cw);
                }
            }
            mxcsr::set(self.saved_mxcsr);
        }
    }
}
