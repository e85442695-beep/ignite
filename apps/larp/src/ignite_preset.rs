//! Ignite 4 GB Low-VRAM & No-RT runtime profile (`--ignite-4gb` / `IGNITE_4GB=1`).
//!
//! Tuned and hardware-benchmarked on NVIDIA GeForce GTX 1650 4 GB GDDR5
//! (Turing TU117, no hardware RT or Tensor Cores) + AMD Ryzen 5 5500 + 16 GB RAM:
//! - Cuts total committed card footprint from ~4,630–4,955 MB down to ~3,946–4,005 MB
//!   via 32 MB placed-resource D3D12 heaps (`LARP_CARD_HEAP_MB=32`), zero retained
//!   evicted mips (`LARP_KEPT_MIPS_MB=0`), zero idle arena retention (`LARP_ARENA_KEEP=0`),
//!   packed copy batches (`LARP_PACK_COPIES=1`), and `--card-budget 1900 --stream-budget 750`.
//! - Pins ~423 MB of active render targets at `HIGH` WDDM residency priority
//!   (`LARP_RESIDENCY_ALIAS_POOL=1`), eliminating PCIe paging thrash (`moved_mb` reduced
//!   from ~1,187 MB down to ~41 MB, `no_room = 0`, `dropped = 0`).
//! - Uses native Series S TAAU (`LARP_UPSCALER=off`) instead of external compute upscalers
//!   (XeSS 2.0 / FSR 3 cost up to ~24 ms/frame on non-Tensor 4 GB GPUs) and disables
//!   blur-inducing post-FX (`depth_of_field`, `vignette`, `dark_edges`, `heat_haze`).
//!
//! Explicit CLI flags and pre-existing `LARP_*` environment variables always win.

use crate::Console;

/// Default host DXGI card budget (in MiB) for 4 GB WDDM GPUs.
/// Keeping `--card-budget` at 950 MiB sets `placement_cap` to 760 MiB so
/// `Pool::Copies` (~665 MiB) stays in upload/system memory instead of locking
/// dedicated GDDR5 VRAM needed by streamed textures and geometry while driving.
pub const DEFAULT_CARD_BUDGET_MB: u64 = 950;

/// Default streaming category budget (in MiB) for 4 GB WDDM GPUs.
pub const DEFAULT_STREAM_BUDGET_MB: u64 = 550;

/// Environment keys applied by the Ignite 4 GB profile when unset in the caller's environment.
pub const IGNITE_4GB_ENV_DEFAULTS: &[(&str, &str)] = &[
    ("LARP_ALLOW_NO_RT", "1"),
    ("LARP_SKIP_SHADOW_MESH", "0"),
    ("LARP_RESOLUTION", "1280x720"),
    ("LARP_UPSCALER", "off"),
    ("LARP_FRAME_GENERATION", "off"),
    ("LARP_SHARPENING", "off"),
    ("LARP_FRAME_RATE", "60"),
    ("LARP_SUBRENDER_WORKERS", "6"),
    ("LARP_PRELOAD_THREADS", "8"),
    ("LARP_PIPELINE_RECOVERY", "1"),
    ("LARP_IN_WORLD_PIPELINE_WORKERS", "3"),
    ("LARP_LAZY_PIPELINES", "1"),
    ("LARP_LAZY_COMPUTE", "1"),
    ("LARP_LAZY_DRAWN_REPLAY", "1"),
    ("LARP_CUT_PSO_PRELOAD", "1"),
    ("LARP_WARM_SIBLINGS", "1"),
    ("LARP_PACK_COPIES", "1"),
    ("LARP_CARD_HEAP_MB", "32"),
    ("LARP_TEX_BLOCK_MB", "8"),
    ("LARP_COMPACT_TEXTURES", "always"),
    ("LARP_DRIVER_CACHE_TRIM", "0"),
    ("LARP_STREAM_PRESSURE_MARGIN_PCT", "0"),
    ("LARP_OPT_RELEASE_HELD", "1"),
    ("LARP_OPT_VIEW_MIRROR", "1"),
    ("LARP_RESIDENCY_ALIAS_POOL", "1"),
    ("LARP_KEPT_MIPS_MB", "0"),
    ("LARP_ARENA_KEEP", "0"),
    ("LARP_DSTORAGE_PRIORITY", "match"),
    ("LARP_RECORD_PRIORITY", "1"),
    ("LARP_TEXTURE_AT_CACHE", "1"),
    ("LARP_UPLOAD_TAILS", "1"),
    ("LARP_STRIPED_SWEEP", "1"),
    ("LARP_THIN_LARGEST_FIRST", "1"),
    ("LARP_AMBIENT_CHROMA_SCRUB", "1"),
    ("LARP_AMBIENT_ONCE", "1"),
    ("LARP_AMBIENT_FAST_RESOLVE", "1"),
    ("LARP_AMBIENT_SPECULAR", "0.25,0.0"),
    ("LARP_AMBIENT_SPECULAR_BOUND", "1"),
    ("LARP_AMBIENT_SPECULAR_FILL", "1"),
    ("LARP_DEPTH_OF_FIELD", "0"),
    ("LARP_VIGNETTE", "0"),
    ("LARP_DARK_EDGES", "0"),
    ("LARP_HEAT_HAZE", "0"),
];

/// Returns `true` when `--ignite-4gb` was passed on the command line or
/// `IGNITE_4GB` is set to a truthy value (`1`, `true`, `yes`, `on`).
pub fn is_enabled(cli_flag: bool) -> bool {
    cli_flag
        || std::env::var("IGNITE_4GB").is_ok_and(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
        })
}

/// Resolves `(console, stream_budget_mb, card_budget_mb)` respecting explicit CLI overrides.
pub fn resolve_run_budgets(
    enabled: bool,
    console: Option<Console>,
    stream_budget: Option<u64>,
    card_budget: Option<u64>,
) -> (Console, Option<u64>, Option<u64>) {
    if !enabled {
        return (
            console.unwrap_or(Console::SeriesX),
            stream_budget,
            card_budget,
        );
    }
    (
        console.unwrap_or(Console::SeriesS),
        stream_budget.or(Some(DEFAULT_STREAM_BUDGET_MB)),
        card_budget.or(Some(DEFAULT_CARD_BUDGET_MB)),
    )
}

/// Populates unset `LARP_*` environment variables for the Ignite 4 GB profile.
///
/// # Safety
/// Must be called on the main thread during startup before spawning any worker
/// threads or loading title/runtime DLLs.
pub unsafe fn apply_env_defaults() {
    for &(key, value) in IGNITE_4GB_ENV_DEFAULTS {
        let already_set = std::env::var_os(key).is_some_and(|v| !v.is_empty());
        if !already_set {
            // SAFETY: guaranteed single-threaded startup by caller contract.
            unsafe {
                std::env::set_var(key, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_run_budgets_preserve_upstream_behavior_when_disabled() {
        let (console, stream, card) = resolve_run_budgets(false, None, None, None);
        assert!(matches!(console, Console::SeriesX));
        assert_eq!(stream, None);
        assert_eq!(card, None);
    }

    #[test]
    fn ignite_4gb_applies_low_vram_defaults_and_respects_explicit_cli_overrides() {
        let (console, stream, card) = resolve_run_budgets(true, None, None, None);
        assert!(matches!(console, Console::SeriesS));
        assert_eq!(stream, Some(550));
        assert_eq!(card, Some(950));

        let (console_x, stream_custom, card_custom) =
            resolve_run_budgets(true, Some(Console::SeriesX), Some(900), Some(2200));
        assert!(matches!(console_x, Console::SeriesX));
        assert_eq!(stream_custom, Some(900));
        assert_eq!(card_custom, Some(2200));
    }
}
