//! Aladdin Design System 0.5 — Paleta de Cores e Tokens de Superfície (ARGB 32-bit)
//! Fusão arquitetural entre a pureza visual e proporções do elementary OS 7
//! e o impacto luminescente neon e gradientes profundos do Garuda Linux (Dr460nized).

// ── Superfícies e Camadas de Profundidade (Elevation Hierarchy) ─────────────
pub const COLOR_SURFACE_L0: u32     = 0x0009_0D14; // Abismo Profundo (Nível 0: Base do Wallpaper)
pub const COLOR_SURFACE_L1: u32     = 0x000F_172A; // Ardósia Espacial (Nível 1: Wingpanel e Dock flutuante)
pub const COLOR_SURFACE_L2: u32     = 0x001E_293B; // Superfície Principal (Nível 2: Janelas, cartões)
pub const COLOR_SURFACE_L3: u32     = 0x0033_4155; // Superfície de Entrada (Nível 3: Inputs, tabelas, popovers)
pub const COLOR_SURFACE_HOVER: u32  = 0x003E_4E66; // Estado Hover de elementos interativos
pub const COLOR_SURFACE_ACTIVE: u32 = 0x0027_3549; // Estado Pressionado / Ativo

// Aliases mantidos para compatibilidade total de código existente
pub const COLOR_BG: u32         = COLOR_SURFACE_L0;
pub const COLOR_CARD: u32       = COLOR_SURFACE_L2;
pub const COLOR_CARD_ALT: u32   = COLOR_SURFACE_L3;
pub const COLOR_TOPPANEL: u32   = 0x000A_0E18;
pub const COLOR_DOCK: u32       = 0x000E_1523;

// ── Bordas e Contornos (Stroke & Focus Tokens) ──────────────────────────────
pub const COLOR_BORDER_SUBTLE: u32 = 0x001E_293B; // Borda de baixo contraste (1px)
pub const COLOR_BORDER: u32        = 0x002D_3748; // Borda padrão neutra
pub const COLOR_BORDER_MUTED: u32  = 0x003E_4A5B; // Borda secundária
pub const COLOR_BORDER_ACT: u32    = 0x0038_BDF8; // Anel de foco ciano (Focus Ring)

// ── Cores de Acento Luminescente (Garuda Neon & elementary Highlights) ───────
pub const COLOR_CYAN: u32       = 0x0038_BDF8; // Ciano Luminescente (Foco principal, Wingpanel timer)
pub const COLOR_CYAN_NEON: u32  = 0x0038_BDF8;
pub const COLOR_PURPLE: u32     = 0x00A8_55F7; // Violeta Garuda Dr460nized (Acentos nobres e FX Glow)
pub const COLOR_VIOLET: u32     = 0x00A8_55F7;
pub const COLOR_EMERALD: u32    = 0x0022_C55E; // Esmeralda / Mint (Status OK, maximizar, telemetria RAM)
pub const COLOR_AMBER: u32      = 0x00F5_9E0B; // Âmbar Solar (Alerta, minimizar, processos em pausa)
pub const COLOR_RUBY: u32       = 0x00EF_4444; // Rubi Carmesim (Fechar janela, perigo, botão sair)
pub const COLOR_BLUE_PRIMARY: u32 = 0x0025_63EB; // Azul Royal (Botões primários, seleções)
pub const COLOR_BLUE_HOVER: u32 = 0x003B_82F6; // Azul Royal Hover

// ── Tipografia e Hierarquia de Texto (WCAG AA Compliance) ───────────────────
pub const COLOR_TEXT_PRI: u32   = 0x00F8_FAFC; // Texto primário de alto contraste (Slate 50)
pub const COLOR_TEXT_SEC: u32   = 0x00CBD5E1; // Texto secundário (Slate 300)
pub const COLOR_TEXT_MUTED: u32 = 0x0094_A3B8; // Texto atenuado, rótulos e atalhos (Slate 400)
pub const COLOR_TEXT_ACCENT: u32= 0x0038_BDF8; // Texto em destaque luminescente

// ── Cores Primitivas e Auxiliares ───────────────────────────────────────────
pub const COLOR_WHITE: u32      = 0x00FF_FFFF;
pub const COLOR_BLACK: u32      = 0x0000_0000;
pub const COLOR_BTN_BG: u32     = COLOR_BLUE_PRIMARY;
pub const COLOR_SHADOW: u32     = 0x0004_060A; // Sombra difusa de janela

// ── Funções Utilitárias de Mistura de Cores (Alpha Blending) ─────────────────
/// Mescla a cor de primeiro plano (`fg`) sobre o fundo (`bg`) com fator `alpha` (0..=255).
/// Operação totalmente inteira e determinística, ideal para sistemas no_std e glassmorphism.
#[inline]
pub fn alpha_blend(bg: u32, fg: u32, alpha: u8) -> u32 {
    if alpha == 0 { return bg; }
    if alpha == 255 { return fg; }

    let a = alpha as u32;
    let inv_a = 255 - a;

    let bg_r = (bg >> 16) & 0xFF;
    let bg_g = (bg >> 8) & 0xFF;
    let bg_b = bg & 0xFF;

    let fg_r = (fg >> 16) & 0xFF;
    let fg_g = (fg >> 8) & 0xFF;
    let fg_b = fg & 0xFF;

    let out_r = (fg_r * a + bg_r * inv_a) / 255;
    let out_g = (fg_g * a + bg_g * inv_a) / 255;
    let out_b = (fg_b * a + bg_b * inv_a) / 255;

    (out_r << 16) | (out_g << 8) | out_b
}

use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

static COMPOSITOR_SIMD_PIXELS: AtomicUsize = AtomicUsize::new(0);
static COMPOSITOR_SIMD_TSC: AtomicU64 = AtomicU64::new(0);

struct AlignedSpan([u8; 256 * 4]);

/// Retorna o backend SIMD ativo no compositor (`avx2`, `sse2` ou `scalar`).
#[inline]
pub fn simd_backend_name() -> &'static str {
    #[cfg(all(feature = "simd", target_arch = "x86_64", target_feature = "avx2"))]
    {
        return "avx2";
    }
    #[cfg(all(feature = "simd", target_arch = "x86_64", target_feature = "sse2"))]
    {
        return "sse2";
    }
    #[allow(unreachable_code)]
    "scalar"
}

/// Mescla uma linha contígua de pixels `0x00RRGGBB` usando `jhcs_backend_simd::rgba_blend_over_u8`
/// (AVX2/FMA com fallback escalar determinístico em `#![no_std]`, zero alocação em heap).
pub fn blend_span_simd(dst_row: &mut [u32], fg: u32, alpha: u8) {
    if dst_row.is_empty() || alpha == 0 {
        return;
    }
    if alpha == 255 {
        for p in dst_row.iter_mut() {
            *p = fg;
        }
        return;
    }

    // SAFETY: RDTSC é instrução não-privilegiada em x86_64 para telemetria [COMPOSITOR-SIMD].
    #[cfg(target_arch = "x86_64")]
    let t0 = unsafe { core::arch::x86_64::_rdtsc() };
    #[cfg(not(target_arch = "x86_64"))]
    let t0 = 0u64;

    let fg_b = (fg & 0xFF) as u8;
    let fg_g = ((fg >> 8) & 0xFF) as u8;
    let fg_r = ((fg >> 16) & 0xFF) as u8;

    let mut dst_buf = AlignedSpan([0u8; 256 * 4]);
    let mut src_buf = AlignedSpan([0u8; 256 * 4]);
    let mut out_buf = AlignedSpan([0u8; 256 * 4]);

    let mut offset = 0usize;
    while offset < dst_row.len() {
        let count = (dst_row.len() - offset).min(256);
        let bytes = count * 4;
        for i in 0..count {
            let bg = dst_row[offset + i];
            let base = i * 4;
            dst_buf.0[base] = (bg & 0xFF) as u8;
            dst_buf.0[base + 1] = ((bg >> 8) & 0xFF) as u8;
            dst_buf.0[base + 2] = ((bg >> 16) & 0xFF) as u8;
            dst_buf.0[base + 3] = 255;

            src_buf.0[base] = fg_b;
            src_buf.0[base + 1] = fg_g;
            src_buf.0[base + 2] = fg_r;
            src_buf.0[base + 3] = alpha;
        }

        #[cfg(feature = "simd")]
        let ok = jhcs_backend_simd::rgba_blend_over_u8(
            &dst_buf.0[..bytes],
            &src_buf.0[..bytes],
            &mut out_buf.0[..bytes],
        )
        .is_ok();
        #[cfg(not(feature = "simd"))]
        let ok = false;

        if ok {
            for i in 0..count {
                let base = i * 4;
                let b = out_buf.0[base] as u32;
                let g = out_buf.0[base + 1] as u32;
                let r = out_buf.0[base + 2] as u32;
                dst_row[offset + i] = (r << 16) | (g << 8) | b;
            }
        } else {
            for p in dst_row[offset..offset + count].iter_mut() {
                *p = alpha_blend(*p, fg, alpha);
            }
        }
        offset += count;
    }

    #[cfg(target_arch = "x86_64")]
    let dt = unsafe { core::arch::x86_64::_rdtsc() }.saturating_sub(t0);
    #[cfg(not(target_arch = "x86_64"))]
    let dt = 0u64;

    COMPOSITOR_SIMD_PIXELS.fetch_add(dst_row.len(), Ordering::Relaxed);
    COMPOSITOR_SIMD_TSC.fetch_add(dt, Ordering::Relaxed);
}

/// Drena os contadores acumulados de composição SIMD (`backend`, `pixels`, `blend_us`).
pub fn take_simd_telemetry() -> (&'static str, usize, u64) {
    let pixels = COMPOSITOR_SIMD_PIXELS.swap(0, Ordering::AcqRel);
    let tsc = COMPOSITOR_SIMD_TSC.swap(0, Ordering::AcqRel);
    // Escala nominal 2 GHz para converter ciclos em microssegundos
    let blend_us = tsc / 2_000;
    (simd_backend_name(), pixels, blend_us)
}
