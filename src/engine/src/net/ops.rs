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

use wide::f32x8;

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
    linear_all(w, b, x.len(), x, out);
}

/// [`linear`] for many inputs of `cols` numbers that lie one after the
/// other, and so do the outputs.
///
/// Four rows of W go at once, and each four take every input before the next
/// four are read. So W is read from memory once and not once per input. Each
/// row keeps the partial sums of [`dot`]: the bits are those of one row and
/// one input at a time.
pub fn linear_all(w: &[f32], b: &[f32], cols: usize, xs: &[f32], out: &mut [f32]) {
    let rows = b.len();
    let whole = rows / 4 * 4;
    for r in (0..whole).step_by(4) {
        let four = &w[r * cols..(r + 4) * cols];
        for (x, o) in xs.chunks_exact(cols).zip(out.chunks_exact_mut(rows)) {
            let sums = dot4(four, x);
            for i in 0..4 {
                o[r + i] = sums[i] + b[r + i];
            }
        }
    }
    for r in whole..rows {
        let row = &w[r * cols..(r + 1) * cols];
        for (x, o) in xs.chunks_exact(cols).zip(out.chunks_exact_mut(rows)) {
            o[r] = dot(row, x) + b[r];
        }
    }
}

/// [`dot`] of `x` with four rows that lie one after the other. The lanes are
/// written with `wide`, because the compiler does not find them for four
/// rows at once. A lane is multiplied and added on its own, never fused.
#[inline]
fn dot4(rows: &[f32], x: &[f32]) -> [f32; 4] {
    let n = x.len();
    let (r0, rest) = rows.split_at(n);
    let (r1, rest) = rest.split_at(n);
    let (r2, r3) = rest.split_at(n);
    let r3 = &r3[..n];
    let (x8, x_rest) = x.as_chunks::<8>();
    let ((r0, e0), (r1, e1)) = (r0.as_chunks::<8>(), r1.as_chunks::<8>());
    let ((r2, e2), (r3, e3)) = (r2.as_chunks::<8>(), r3.as_chunks::<8>());
    let mut acc = [f32x8::ZERO; 4];
    for ((((x, w0), w1), w2), w3) in x8.iter().zip(r0).zip(r1).zip(r2).zip(r3) {
        let x = f32x8::from_array(*x);
        acc[0] += f32x8::from_array(*w0) * x;
        acc[1] += f32x8::from_array(*w1) * x;
        acc[2] += f32x8::from_array(*w2) * x;
        acc[3] += f32x8::from_array(*w3) * x;
    }
    let end = |a: f32x8, rest: &[f32]| {
        let a = a.to_array();
        let mut sum = ((a[0] + a[4]) + (a[1] + a[5])) + ((a[2] + a[6]) + (a[3] + a[7]));
        for (w, x) in rest.iter().zip(x_rest) {
            sum += w * x;
        }
        sum
    };
    [
        end(acc[0], e0),
        end(acc[1], e1),
        end(acc[2], e2),
        end(acc[3], e3),
    ]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_rows_and_inputs_at_once_give_the_same_bits() {
        let number = |i: usize| ((i * 7919 % 2003) as f32 - 1001.0) / 317.0;
        for (rows, cols) in [(1, 5), (4, 8), (7, 24), (10, 37), (16, 256), (3, 1), (9, 7)] {
            let w: Vec<f32> = (0..rows * cols).map(number).collect();
            let xs: Vec<f32> = (0..3 * cols).map(|i| number(i + 13)).collect();
            let b: Vec<f32> = (0..rows).map(|i| number(i + 77)).collect();
            let mut out = vec![0f32; 3 * rows];
            linear_all(&w, &b, cols, &xs, &mut out);
            for (i, o) in out.iter().enumerate() {
                let (x, r) = (&xs[i / rows * cols..(i / rows + 1) * cols], i % rows);
                let alone = dot(&w[r * cols..(r + 1) * cols], x) + b[r];
                assert_eq!(o.to_bits(), alone.to_bits(), "{rows}x{cols}, output {i}");
            }
        }
    }
}
