use super::{
    Cc, LinkerFlavor, Lld, MergeFunctions, PanicStrategy, RelocModel, Target, TargetOptions,
};

pub fn target() -> Target {
    Target {
        llvm_target: "aarch64-unknown-none".into(),
        pointer_data_size: 64,
        pointer_memory_size: 128,
        data_layout: "e-m:e-pf200:128:128:128:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-A200-P200-G200".into(),
        arch: "aarch64".into(),
        options: TargetOptions {
            linker_flavor: LinkerFlavor::Gnu(Cc::No, Lld::Yes),
            linker: Some("rust-lld".into()),
            features: "+morello,+c64".into(),
            llvm_abiname: "purecap".into(),
            abi: "purecap".into(),
            max_atomic_width: Some(128),
            // Atomic pointers are supported and converting to integers
            // invalidates capabilities so we *must* use atomic pointers.
            atomic_pointers_via_integers: false,
            // TODO: figure out why this optimisation causes crashes when building libc.
            merge_functions: MergeFunctions::Disabled,
            relocation_model: RelocModel::Static,
            disable_redzone: true,
            panic_strategy: PanicStrategy::Abort,
            ..Default::default()
        },
    }
}
