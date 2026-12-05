//! The arithmetic of the forward pass. The same code runs natively and in
//! WASM, so both give the same bits (spec 020, open point D):
//!
//! - Sums run in a fixed order. A dot product keeps eight partial sums and
//!   adds them in a fixed tree; the compiler may put the eight lanes in SIMD
//!   registers (it may not reorder the additions), so the result does not
//!   depend on the target.
//! - exp and erf come from `libm` on every target (criterion 13). sqrt is
//!   correctly rounded by IEEE 754 everywhere.
//! - Rust never fuses a multiply and an add on its own.

/// Sum of a[i] * b[i], with eight partial sums in a fixed order.
#[inline]
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    debug_assert_eq!(a.len(), b.len());
    let n = a.len().min(b.len());
    let mut acc = [0f32; 8];
    let mut chunks_a = a[..n].chunks_exact(8);
    let mut chunks_b = b[..n].chunks_exact(8);
    for (x, y) in (&mut chunks_a).zip(&mut chunks_b) {
        for lane in 0..8 {
            acc[lane] += x[lane] * y[lane];
        }
    }
    let mut sum = ((acc[0] + acc[4]) + (acc[1] + acc[5])) + ((acc[2] + acc[6]) + (acc[3] + acc[7]));
    for (x, y) in chunks_a.remainder().iter().zip(chunks_b.remainder()) {
        sum += x * y;
    }
    sum
}

/// Sum of the values, in the same order as `dot`.
#[inline]
pub fn sum(a: &[f32]) -> f32 {
    let mut acc = [0f32; 8];
    let mut chunks = a.chunks_exact(8);
    for x in &mut chunks {
        for lane in 0..8 {
            acc[lane] += x[lane];
        }
    }
    let mut total =
        ((acc[0] + acc[4]) + (acc[1] + acc[5])) + ((acc[2] + acc[6]) + (acc[3] + acc[7]));
    for x in chunks.remainder() {
        total += x;
    }
    total
}

/// out = W x + b, with W row-major (out rows of `x.len()` columns), as
/// PyTorch's `nn.Linear` keeps it.
pub fn linear(w: &[f32], b: &[f32], x: &[f32], out: &mut [f32]) {
    let cols = x.len();
    for (o, (row, bias)) in out.iter_mut().zip(w.chunks_exact(cols).zip(b)) {
        *o = dot(row, x) + bias;
    }
}

/// LayerNorm over the last axis: (x - mean) / sqrt(var + eps) * w + b, with
/// the biased variance, as `nn.LayerNorm`.
pub fn layer_norm(x: &[f32], w: &[f32], b: &[f32], eps: f32, out: &mut [f32]) {
    let n = x.len() as f32;
    let mean = sum(x) / n;
    let mut var_acc = [0f32; 8];
    let mut chunks = x.chunks_exact(8);
    for c in &mut chunks {
        for lane in 0..8 {
            let d = c[lane] - mean;
            var_acc[lane] += d * d;
        }
    }
    let mut var = ((var_acc[0] + var_acc[4]) + (var_acc[1] + var_acc[5]))
        + ((var_acc[2] + var_acc[6]) + (var_acc[3] + var_acc[7]));
    for v in chunks.remainder() {
        let d = v - mean;
        var += d * d;
    }
    let inv = 1.0 / libm::sqrtf(var / n + eps);
    for ((o, &v), (&wi, &bi)) in out.iter_mut().zip(x).zip(w.iter().zip(b)) {
        *o = (v - mean) * inv * wi + bi;
    }
}

/// GELU in its erf form, as `F.gelu` with no approximation.
#[inline]
pub fn gelu(x: f32) -> f32 {
    x * 0.5 * (1.0 + libm::erff(x * core::f32::consts::FRAC_1_SQRT_2))
}

/// ReLU.
#[inline]
pub fn relu(x: f32) -> f32 {
    if x > 0.0 { x } else { 0.0 }
}

/// Softmax of logits where -inf marks an illegal slot (probability exactly
/// 0). The maximum is taken off first. All -inf gives all zero.
pub fn masked_softmax(logits: &[f32]) -> Vec<f32> {
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if max == f32::NEG_INFINITY {
        return vec![0.0; logits.len()];
    }
    let exps: Vec<f32> = logits
        .iter()
        .map(|&l| {
            if l == f32::NEG_INFINITY {
                0.0
            } else {
                libm::expf(l - max)
            }
        })
        .collect();
    let total: f32 = exps.iter().sum();
    exps.into_iter().map(|e| e / total).collect()
}

/// Softmax of attention scores, in place: scores[..n] become weights.
pub fn softmax_in_place(scores: &mut [f32]) {
    let max = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut total = 0f32;
    for s in scores.iter_mut() {
        *s = libm::expf(*s - max);
        total += *s;
    }
    for s in scores.iter_mut() {
        *s /= total;
    }
}
