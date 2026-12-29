//! The weight file: safetensors (spec 020, open point A; D177), read and
//! written here with no extra dependency.
//!
//! Layout: 8 bytes, the header's length as a little-endian u64; the header,
//! JSON: one entry per tensor `{"dtype", "shape", "data_offsets": [start,
//! end]}` and `"__metadata__"`, a map of strings; then the tensors' bytes,
//! little-endian, offsets counted from the end of the header. The golden
//! files of the forward pass use the same format.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::{Map, Value};

/// A tensor's element type as safetensors names it. Only the types this
/// project writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dtype {
    F32,
    F16,
    I32,
    I16,
    I8,
    U8,
}

impl Dtype {
    pub const fn name(self) -> &'static str {
        match self {
            Dtype::F32 => "F32",
            Dtype::F16 => "F16",
            Dtype::I32 => "I32",
            Dtype::I16 => "I16",
            Dtype::I8 => "I8",
            Dtype::U8 => "U8",
        }
    }

    pub const fn size(self) -> usize {
        match self {
            Dtype::F32 | Dtype::I32 => 4,
            Dtype::F16 | Dtype::I16 => 2,
            Dtype::I8 | Dtype::U8 => 1,
        }
    }

    fn from_name(name: &str) -> Option<Dtype> {
        [
            Dtype::F32,
            Dtype::F16,
            Dtype::I32,
            Dtype::I16,
            Dtype::I8,
            Dtype::U8,
        ]
        .into_iter()
        .find(|d| d.name() == name)
    }
}

impl fmt::Display for Dtype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One tensor: its type, its shape and its little-endian bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Tensor {
    dtype: Dtype,
    shape: Vec<usize>,
    bytes: Vec<u8>,
}

impl Tensor {
    pub fn f32(shape: Vec<usize>, values: Vec<f32>) -> Tensor {
        assert_eq!(
            shape.iter().product::<usize>(),
            values.len(),
            "shape and values"
        );
        let bytes = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        Tensor {
            dtype: Dtype::F32,
            shape,
            bytes,
        }
    }

    /// f32 values rounded to f16, to nearest, ties to even.
    pub fn f16_from_f32(shape: Vec<usize>, values: &[f32]) -> Tensor {
        assert_eq!(
            shape.iter().product::<usize>(),
            values.len(),
            "shape and values"
        );
        let bytes = values
            .iter()
            .flat_map(|&v| f32_to_f16(v).to_le_bytes())
            .collect();
        Tensor {
            dtype: Dtype::F16,
            shape,
            bytes,
        }
    }

    pub fn i32(shape: Vec<usize>, values: Vec<i32>) -> Tensor {
        assert_eq!(
            shape.iter().product::<usize>(),
            values.len(),
            "shape and values"
        );
        let bytes = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        Tensor {
            dtype: Dtype::I32,
            shape,
            bytes,
        }
    }

    pub fn dtype(&self) -> Dtype {
        self.dtype
    }

    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    pub fn len(&self) -> usize {
        self.shape.iter().product()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The values as f32: F32 as they are, F16 converted, integers cast.
    pub fn to_f32(&self) -> Vec<f32> {
        match self.dtype {
            Dtype::F32 => self
                .bytes
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect(),
            Dtype::F16 => self
                .bytes
                .chunks_exact(2)
                .map(|b| f16_to_f32(u16::from_le_bytes([b[0], b[1]])))
                .collect(),
            Dtype::I32 => self.to_i64().into_iter().map(|v| v as f32).collect(),
            Dtype::I16 => self.to_i64().into_iter().map(|v| v as f32).collect(),
            Dtype::I8 => self.bytes.iter().map(|&b| f32::from(b as i8)).collect(),
            Dtype::U8 => self.bytes.iter().map(|&b| f32::from(b)).collect(),
        }
    }

    /// The values as integers. Floats are not converted: their bit patterns
    /// would mean nothing, so they give an empty vector.
    pub fn to_i64(&self) -> Vec<i64> {
        match self.dtype {
            Dtype::I32 => self
                .bytes
                .chunks_exact(4)
                .map(|b| i64::from(i32::from_le_bytes([b[0], b[1], b[2], b[3]])))
                .collect(),
            Dtype::I16 => self
                .bytes
                .chunks_exact(2)
                .map(|b| i64::from(i16::from_le_bytes([b[0], b[1]])))
                .collect(),
            Dtype::I8 => self.bytes.iter().map(|&b| i64::from(b as i8)).collect(),
            Dtype::U8 => self.bytes.iter().map(|&b| i64::from(b)).collect(),
            Dtype::F32 | Dtype::F16 => Vec::new(),
        }
    }
}

/// A parsed file: its tensors by name and its metadata.
#[derive(Clone, Debug, Default)]
pub struct File {
    pub tensors: BTreeMap<String, Tensor>,
    pub metadata: BTreeMap<String, String>,
}

/// Why bytes are not a weight file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatError(pub String);

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a safetensors file: {}", self.0)
    }
}

/// Reads a safetensors file from bytes.
pub fn parse(bytes: &[u8]) -> Result<File, FormatError> {
    let bad = |what: &str| FormatError(what.to_string());
    let head: [u8; 8] = bytes
        .get(..8)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| bad("shorter than 8 bytes"))?;
    let header_len = usize::try_from(u64::from_le_bytes(head)).map_err(|_| bad("header length"))?;
    let data_start = 8usize
        .checked_add(header_len)
        .filter(|&end| end <= bytes.len())
        .ok_or_else(|| bad("the header runs past the end"))?;
    let header: Value = serde_json::from_slice(&bytes[8..data_start])
        .map_err(|e| bad(&format!("header JSON: {e}")))?;
    let header = header
        .as_object()
        .ok_or_else(|| bad("the header is not a JSON object"))?;
    let data = &bytes[data_start..];
    let mut file = File::default();
    for (name, entry) in header {
        if name == "__metadata__" {
            let map = entry
                .as_object()
                .ok_or_else(|| bad("__metadata__ is not an object"))?;
            for (key, value) in map {
                let text = value
                    .as_str()
                    .ok_or_else(|| bad(&format!("metadata {key} is not a string")))?;
                file.metadata.insert(key.clone(), text.to_string());
            }
            continue;
        }
        let dtype_name = entry["dtype"]
            .as_str()
            .ok_or_else(|| bad(&format!("{name}: no dtype")))?;
        let dtype = Dtype::from_name(dtype_name)
            .ok_or_else(|| bad(&format!("{name}: dtype {dtype_name} is not read here")))?;
        let shape: Vec<usize> = entry["shape"]
            .as_array()
            .ok_or_else(|| bad(&format!("{name}: no shape")))?
            .iter()
            .map(|d| d.as_u64().and_then(|d| usize::try_from(d).ok()))
            .collect::<Option<_>>()
            .ok_or_else(|| bad(&format!("{name}: shape")))?;
        let offsets = entry["data_offsets"]
            .as_array()
            .filter(|o| o.len() == 2)
            .ok_or_else(|| bad(&format!("{name}: data_offsets")))?;
        let start = offsets[0].as_u64().and_then(|v| usize::try_from(v).ok());
        let end = offsets[1].as_u64().and_then(|v| usize::try_from(v).ok());
        let (Some(start), Some(end)) = (start, end) else {
            return Err(bad(&format!("{name}: data_offsets")));
        };
        let count = shape.iter().try_fold(1usize, |a, &d| a.checked_mul(d));
        let expected = count.and_then(|c| c.checked_mul(dtype.size()));
        if start > end || end > data.len() || Some(end - start) != expected {
            return Err(bad(&format!(
                "{name}: data_offsets do not fit its shape and type"
            )));
        }
        file.tensors.insert(
            name.clone(),
            Tensor {
                dtype,
                shape,
                bytes: data[start..end].to_vec(),
            },
        );
    }
    Ok(file)
}

/// Writes tensors and metadata as a safetensors file. The tensors' bytes
/// follow in the order given; the header is padded with spaces to a multiple
/// of 8 bytes, as the format's reference writer does.
pub fn write(tensors: &[(String, Tensor)], metadata: &BTreeMap<String, String>) -> Vec<u8> {
    let mut header = Map::new();
    if !metadata.is_empty() {
        let meta: Map<String, Value> = metadata
            .iter()
            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
            .collect();
        header.insert("__metadata__".into(), Value::Object(meta));
    }
    let mut offset = 0usize;
    for (name, tensor) in tensors {
        let end = offset + tensor.bytes.len();
        header.insert(
            name.clone(),
            serde_json::json!({
                "dtype": tensor.dtype.name(),
                "shape": tensor.shape,
                "data_offsets": [offset, end],
            }),
        );
        offset = end;
    }
    let mut text = serde_json::to_vec(&Value::Object(header)).expect("a JSON map");
    while !text.len().is_multiple_of(8) {
        text.push(b' ');
    }
    let mut out = Vec::with_capacity(8 + text.len() + offset);
    out.extend_from_slice(&(text.len() as u64).to_le_bytes());
    out.extend_from_slice(&text);
    for (_, tensor) in tensors {
        out.extend_from_slice(&tensor.bytes);
    }
    out
}

/// IEEE 754 half to single precision. Exact: every half is a single.
pub fn f16_to_f32(h: u16) -> f32 {
    let sign = u32::from(h >> 15) << 31;
    let exponent = u32::from((h >> 10) & 0x1f);
    let mantissa = u32::from(h & 0x3ff);
    let bits = match exponent {
        0 if mantissa == 0 => sign,
        0 => {
            // Subnormal: mantissa * 2^-24, exact in f32.
            let value = mantissa as f32 * (1.0 / 16_777_216.0);
            return if sign != 0 { -value } else { value };
        }
        31 => sign | 0x7f80_0000 | (mantissa << 13),
        _ => sign | ((exponent + 112) << 23) | (mantissa << 13),
    };
    f32::from_bits(bits)
}

/// Single to half precision, to nearest, ties to even (as NumPy and PyTorch).
pub fn f32_to_f16(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32;
    let mantissa = bits & 0x007f_ffff;
    if exponent == 0xff {
        // Infinity, or NaN with a quiet bit kept.
        return sign | 0x7c00 | if mantissa != 0 { 0x0200 } else { 0 };
    }
    let e = exponent - 127 + 15;
    if e >= 31 {
        return sign | 0x7c00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        // Subnormal half: shift the full mantissa (with its hidden bit) right.
        let full = mantissa | 0x0080_0000;
        let shift = (14 - e) as u32;
        let half = full >> shift;
        let rest = full & ((1 << shift) - 1);
        let halfway = 1 << (shift - 1);
        let round = u32::from(rest > halfway || (rest == halfway && half & 1 == 1));
        return sign | (half + round) as u16;
    }
    let half = ((e as u32) << 10) | (mantissa >> 13);
    let rest = mantissa & 0x1fff;
    let round = u32::from(rest > 0x1000 || (rest == 0x1000 && half & 1 == 1));
    // A carry out of the mantissa raises the exponent, which is right; up to infinity.
    sign | (half + round) as u16
}
