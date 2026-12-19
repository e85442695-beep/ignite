//! Ignite 4 GB Low-VRAM & No-RT runtime profile (`--ignite-4gb` / `IGNITE_4GB=1`).
//!
//! Tuned and hardware-benchmarked on NVIDIA GeForce GTX 1650 4 GB GDDR5
//! (Turing TU117, no hardware RT or Tensor Cores, DP4a INT8 enabled) + AMD Ryzen 5 5500 + 16 GB RAM:
//! - Keeps total committed card footprint safely under the ~3.95 GB WDDM ceiling (~3.65–3.75 GB)
//!   via 32 MB placed-resource D3D12 heaps (`LARP_CARD_HEAP_MB=32`), zero retained
//!   evicted mips (`LARP_KEPT_MIPS_MB=0`), zero idle arena retention (`LARP_ARENA_KEEP=0`),
//!   packed copy batches (`LARP_PACK_COPIES=1`), `LARP_STREAM_PRESSURE_MARGIN_PCT=0` (`card_floor=2`
//!   so close-up `band 3` textures stay crisp), and `--card-budget 850 --stream-budget 480`.
//! - Eliminates non-RT indirect-lighting shimmer and un-denoised screen-space IGN grain via
//!   `LARP_AMBIENT=0.55`, `LARP_AMBIENT_SHADE=0.0,0.4`, `LARP_AMBIENT_HOLD=0.85`,
//!   `LARP_AMBIENT_TURN_HOLD=1`, `LARP_AMBIENT_WORLD_CACHE=1`, and `LARP_AMBIENT_SPECULAR=0.20,0.0`.
//! - Leaves `upscaler`, `upscaler_mode`, `upscaler_sharpening`, `frame_generation`, `frame_generator`,
//!   and `frame_rate` to `settings.ini` (`upscaler = xess`, `upscaler_sharpening = off`, `mvfg 2x`)
//!   so the in-game `F10` menu stays completely unlocked for live switching.
//!
//! Explicit CLI flags and pre-existing `LARP_*` environment variables always win.

use crate::Console;

/// Default host DXGI card budget (in MiB) for 4 GB WDDM GPUs.
/// Keeping `--card-budget` at 850 MiB keeps `Pool::Copies` in upload/system memory
/// and leaves ~250+ MiB headroom under the 3,977 MiB WDDM local budget for DP4a XeSS 2.0 + MVFG 2x.
pub const DEFAULT_CARD_BUDGET_MB: u64 = 850;

/// Default streaming category budget (in MiB) for 4 GB WDDM GPUs.
pub const DEFAULT_STREAM_BUDGET_MB: u64 = 480;

/// Environment keys applied by the Ignite 4 GB profile when unset in the caller's environment.
pub const IGNITE_4GB_ENV_DEFAULTS: &[(&str, &str)] = &[
    ("LARP_ALLOW_NO_RT", "1"),
    ("LARP_SKIP_SHADOW_MESH", "0"),
    ("LARP_RESOLUTION", "1280x720"),
    ("LARP_SUBRENDER_WORKERS", "6"),
    ("LARP_PRELOAD_THREADS", "8"),
    ("LARP_PIPELINE_RECOVERY", "1"),
    ("LARP_IN_WORLD_PIPELINE_WORKERS", "3"),
    ("LARP_LAZY_PIPELINES", "0"),
    ("LARP_LAZY_COMPUTE", "1"),
    ("LARP_LAZY_DRAWN_REPLAY", "1"),
    ("LARP_CUT_PSO_PRELOAD", "0"),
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
    ("LARP_AMBIENT", "0.55"),
    ("LARP_AMBIENT_SHADE", "0.0,0.4"),
    ("LARP_AMBIENT_HOLD", "0.85"),
    ("LARP_AMBIENT_TURN_HOLD", "1"),
    ("LARP_AMBIENT_WORLD_CACHE", "1"),
    ("LARP_AMBIENT_CHROMA_SCRUB", "1"),
    ("LARP_AMBIENT_ONCE", "1"),
    ("LARP_AMBIENT_FAST_RESOLVE", "1"),
    ("LARP_AMBIENT_SPECULAR", "0.20,0.0"),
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
        assert_eq!(stream, Some(480));
        assert_eq!(card, Some(850));

        let (console_x, stream_custom, card_custom) =
            resolve_run_budgets(true, Some(Console::SeriesX), Some(900), Some(2200));
        assert!(matches!(console_x, Console::SeriesX));
        assert_eq!(stream_custom, Some(900));
        assert_eq!(card_custom, Some(2200));
    }

    #[test]
    fn ignite_4gb_keeps_f10_picture_controls_unlocked_and_stabilizes_ambient() {
        let locked = [
            "LARP_UPSCALER",
            "LARP_UPSCALER_SCALE",
            "LARP_SHARPENING",
            "LARP_FRAME_GENERATION",
            "LARP_FRAME_GENERATOR",
            "LARP_FRAME_RATE",
        ];
        for key in locked {
            assert!(
                IGNITE_4GB_ENV_DEFAULTS.iter().all(|&(k, _)| k != key),
                "{key} must remain unlocked for settings.ini and F10"
            );
        }
        assert!(IGNITE_4GB_ENV_DEFAULTS.contains(&("LARP_AMBIENT_SHADE", "0.0,0.4")));
        assert!(IGNITE_4GB_ENV_DEFAULTS.contains(&("LARP_AMBIENT_WORLD_CACHE", "1")));
        assert!(IGNITE_4GB_ENV_DEFAULTS.contains(&("LARP_AMBIENT_TURN_HOLD", "1")));
    }
}
