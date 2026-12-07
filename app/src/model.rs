use std::collections::BTreeSet;

pub const A: usize = 0;
pub const C: usize = 1;
pub const G: usize = 2;
pub const T: usize = 3;
pub const BASES: [u8; 4] = [b'A', b'C', b'G', b'T'];
const SAMPLES_PER_BASE: usize = 24;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceSource {
    Sample,
    Embedded,
    Estimated,
}

impl TraceSource {
    pub fn status(self) -> &'static str {
        match self {
            Self::Sample => "Demo trace ready",
            Self::Embedded => "Trace decoded",
            Self::Estimated => "Preview synthesized from base calls",
        }
    }
}

pub struct SequenceDocument {
    pub name: String,
    pub format: String,
    pub sequence: Vec<u8>,
    pub original: Vec<u8>,
    pub qualities: Vec<u8>,
    pub traces: [Vec<f32>; 4],
    pub peaks: Vec<f32>,
    pub source: TraceSource,
    pub edited: BTreeSet<usize>,
}

impl SequenceDocument {
    pub fn new(
        name: String,
        format: String,
        sequence: Vec<u8>,
        qualities: Vec<u8>,
        mut traces: [Vec<f32>; 4],
        peaks: Vec<f32>,
        source: TraceSource,
    ) -> Self {
        let reference_signal = robust_reference_signal(&traces, &peaks, &sequence);
        if reference_signal > 0.0 {
            for trace in &mut traces {
                for value in trace {
                    *value = (*value / reference_signal).max(0.0);
                }
            }
        }
        let original = sequence.clone();
        Self {
            name,
            format,
            sequence,
            original,
            qualities,
            traces,
            peaks,
            source,
            edited: BTreeSet::new(),
        }
    }

    pub fn demo(name: &str, len: usize, seed: u64) -> Self {
        let mut state = seed.max(1);
        let mut sequence = Vec::with_capacity(len);
        for _ in 0..len {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let roll = (state % 100) as u8;
            sequence.push(match roll {
                0..=27 => b'A',
                28..=50 => b'C',
                51..=76 => b'G',
                _ => b'T',
            });
        }
        if len > 12 {
            sequence[..3].copy_from_slice(b"ATG");
            sequence[410.min(len - 1)] = b'A';
        }
        let mut qualities = (0..len)
            .map(|i| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let jitter = (state % 9) as i16 - 4;
                let start = 16.0 + 26.0 * (1.0 - (-(i as f32) / 34.0).exp());
                let end_distance = len.saturating_sub(i + 1);
                let end_penalty = if end_distance < 85 {
                    (85 - end_distance) as f32 * 0.20
                } else {
                    0.0
                };
                (start - end_penalty + jitter as f32).clamp(5.0, 48.0) as u8
            })
            .collect::<Vec<_>>();
        if len > 417 {
            qualities[417] = 42;
            sequence[417] = b'A';
        }
        let (traces, peaks) = synthesize_trace(&sequence, &qualities);
        Self::new(
            name.to_owned(),
            "AB1".to_owned(),
            sequence,
            qualities,
            traces,
            peaks,
            TraceSource::Sample,
        )
    }

    pub fn from_sequence(
        name: String,
        format: String,
        sequence: Vec<u8>,
        qualities: Vec<u8>,
    ) -> Self {
        let (traces, peaks) = synthesize_trace(&sequence, &qualities);
        Self::new(
            name,
            format,
            sequence,
            qualities,
            traces,
            peaks,
            TraceSource::Estimated,
        )
    }

    pub fn len(&self) -> usize {
        self.sequence.len()
    }

    pub fn mean_quality(&self) -> Option<f32> {
        if self.qualities.is_empty() {
            None
        } else {
            Some(
                self.qualities.iter().map(|&q| q as f32).sum::<f32>() / self.qualities.len() as f32,
            )
        }
    }

    pub fn high_quality_fraction(&self) -> Option<f32> {
        if self.qualities.is_empty() {
            None
        } else {
            Some(
                self.qualities.iter().filter(|&&q| q >= 20).count() as f32
                    / self.qualities.len() as f32,
            )
        }
    }

    pub fn base_name(base: u8) -> &'static str {
        match base {
            b'A' => "Adenine",
            b'C' => "Cytosine",
            b'G' => "Guanine",
            b'T' => "Thymine",
            _ => "Unspecified base",
        }
    }

    pub fn set_base(&mut self, index: usize, base: u8) {
        if index < self.sequence.len() && BASES.contains(&base) {
            self.sequence[index] = base;
            if self.original[index] == base {
                self.edited.remove(&index);
            } else {
                self.edited.insert(index);
            }
        }
    }

    pub fn reverse_complement(&mut self) {
        self.sequence.reverse();
        for base in &mut self.sequence {
            *base = complement(*base);
        }
        self.original.reverse();
        for base in &mut self.original {
            *base = complement(*base);
        }
        self.qualities.reverse();
        for trace in &mut self.traces {
            trace.reverse();
        }
        let max_sample = self.traces[0].len().saturating_sub(1) as f32;
        self.peaks.reverse();
        for peak in &mut self.peaks {
            *peak = (max_sample - *peak).max(0.0);
        }
        let len = self.sequence.len();
        self.edited = self
            .edited
            .iter()
            .filter_map(|&i| len.checked_sub(i + 1))
            .collect();
    }

    pub fn sequence_string(&self) -> String {
        String::from_utf8_lossy(&self.sequence).into_owned()
    }

    pub fn slice_string(&self, range: std::ops::Range<usize>) -> String {
        let start = range.start.min(self.sequence.len());
        let end = range.end.clamp(start, self.sequence.len());
        String::from_utf8_lossy(&self.sequence[start..end]).into_owned()
    }

    pub fn gc_fraction(&self, range: std::ops::Range<usize>) -> f32 {
        let start = range.start.min(self.sequence.len());
        let end = range.end.clamp(start, self.sequence.len());
        let slice = &self.sequence[start..end];
        if slice.is_empty() {
            return 0.0;
        }
        let gc = slice
            .iter()
            .filter(|&&b| matches!(b, b'G' | b'C' | b'g' | b'c'))
            .count();
        gc as f32 / slice.len() as f32
    }

    pub fn mean_quality_in(&self, range: std::ops::Range<usize>) -> Option<f32> {
        if self.qualities.is_empty() {
            return None;
        }
        let start = range.start.min(self.qualities.len());
        let end = range.end.clamp(start, self.qualities.len());
        let slice = &self.qualities[start..end];
        if slice.is_empty() {
            None
        } else {
            Some(slice.iter().map(|&q| q as f32).sum::<f32>() / slice.len() as f32)
        }
    }

    pub fn fasta(&self) -> String {
        let mut output = format!(
            ">{} length={} mean_quality={}\n",
            self.name,
            self.len(),
            self.mean_quality()
                .map(|q| format!("{:.1}", q))
                .unwrap_or_else(|| "unscored".to_owned())
        );
        for chunk in self.sequence.chunks(80) {
            output.push_str(&String::from_utf8_lossy(chunk));
            output.push('\n');
        }
        output
    }

    pub fn csv(&self) -> String {
        let mut output = String::from("position,base,quality,edited\n");
        for (i, &base) in self.sequence.iter().enumerate() {
            let quality = self
                .qualities
                .get(i)
                .map(|q| q.to_string())
                .unwrap_or_default();
            output.push_str(&format!(
                "{},{},{},{}\n",
                i + 1,
                base as char,
                quality,
                self.edited.contains(&i)
            ));
        }
        output
    }

    pub fn position_at_base(&self, base: f32) -> f32 {
        if self.peaks.is_empty() {
            return 0.0;
        }
        let max = self.peaks.len().saturating_sub(1) as f32;
        let base = base.clamp(0.0, max);
        let low = base.floor() as usize;
        let high = base.ceil() as usize;
        let fraction = base - low as f32;
        self.peaks[low] + (self.peaks[high] - self.peaks[low]) * fraction
    }

    pub fn signal_at_base(&self, index: usize) -> [f32; 4] {
        let sample = self.peaks.get(index).copied().unwrap_or(0.0);
        std::array::from_fn(|channel| sample_trace(&self.traces[channel], sample))
    }

    pub fn local_scale_for_range(&self, range: std::ops::Range<usize>) -> f32 {
        if range.is_empty() || self.peaks.is_empty() {
            return 1.0;
        }
        let mut heights = Vec::with_capacity(range.len());
        for idx in range {
            if let Some(&pos) = self.peaks.get(idx) {
                let sample = pos.round().max(0.0) as usize;
                let mut best = 0.0_f32;
                for ch in 0..4 {
                    if let Some(&v) = self.traces[ch].get(sample) {
                        best = best.max(v);
                    }
                }
                if best > 0.0 {
                    heights.push(best);
                }
            }
        }
        if heights.len() < 4 {
            return 1.0;
        }
        heights.sort_by(|a, b| a.total_cmp(b));
        let p92 = heights[((heights.len() - 1) * 92) / 100];
        if p92 <= 1e-4 {
            1.0
        } else {
            // Boost quiet regions gently while keeping extreme spikes clipped cleanly at top
            (0.92 / p92).clamp(0.45, 5.0)
        }
    }
}

fn robust_reference_signal(traces: &[Vec<f32>; 4], peaks: &[f32], sequence: &[u8]) -> f32 {
    let global_max = traces
        .iter()
        .flat_map(|trace| trace.iter())
        .copied()
        .fold(0.0_f32, f32::max);
    if global_max <= 0.0 {
        return 0.0;
    }

    let n = peaks.len().min(sequence.len());
    if n < 8 {
        return global_max;
    }

    // Ignore primer-front dye blobs and far 3' tail when enough called bases exist
    let trim_start = if n >= 50 { (n / 18).min(30) } else { 0 };
    let trim_end = if n >= 50 {
        n.saturating_sub((n / 20).min(25))
    } else {
        n
    };
    let index_range = if trim_end > trim_start + 6 {
        trim_start..trim_end
    } else {
        0..n
    };

    let mut called_heights = Vec::with_capacity(index_range.len());
    for i in index_range {
        let sample = peaks[i].round().max(0.0) as usize;
        let mut h = 0.0_f32;
        if let Some(ch) = channel_for_base(sequence[i]) {
            if let Some(&v) = traces[ch].get(sample) {
                h = v;
            }
        }
        if h <= 0.0 {
            for trace in traces {
                if let Some(&v) = trace.get(sample) {
                    h = h.max(v);
                }
            }
        }
        if h > 0.0 {
            called_heights.push(h);
        }
    }

    if called_heights.len() < 6 {
        return global_max;
    }

    called_heights.sort_by(|a, b| a.total_cmp(b));
    let median = called_heights[called_heights.len() / 2];
    let p90 = called_heights[((called_heights.len() - 1) * 90) / 100];
    let p95 = called_heights[((called_heights.len() - 1) * 95) / 100];

    // Reference height puts typical strong called peaks near ~82-92% of the track height,
    // preventing massive uncalled dye blobs or single outlier spikes from squashing real peaks.
    let target = if median > 0.0 && p95 > median * 2.6 {
        (median * 1.65).max(p90 * 1.05)
    } else {
        p95 * 1.08
    };

    target.clamp(global_max * 0.015, global_max)
}

pub fn channel_for_base(base: u8) -> Option<usize> {
    match base {
        b'A' | b'a' => Some(A),
        b'C' | b'c' => Some(C),
        b'G' | b'g' => Some(G),
        b'T' | b't' => Some(T),
        _ => None,
    }
}

pub fn complement(base: u8) -> u8 {
    match base {
        b'A' => b'T',
        b'C' => b'G',
        b'G' => b'C',
        b'T' => b'A',
        _ => b'N',
    }
}

pub fn sample_trace(trace: &[f32], position: f32) -> f32 {
    if trace.is_empty() {
        return 0.0;
    }
    let max = trace.len().saturating_sub(1) as f32;
    let position = position.clamp(0.0, max);
    let i1 = position.floor() as usize;
    let t = position - i1 as f32;
    if t.abs() < 1e-6 || trace.len() < 4 {
        let high = (i1 + 1).min(trace.len() - 1);
        return trace[i1] + (trace[high] - trace[i1]) * t;
    }
    let i0 = i1.saturating_sub(1);
    let i2 = (i1 + 1).min(trace.len() - 1);
    let i3 = (i1 + 2).min(trace.len() - 1);
    let p0 = trace[i0];
    let p1 = trace[i1];
    let p2 = trace[i2];
    let p3 = trace[i3];
    // Catmull-Rom cubic spline interpolation, clamped to non-negative signal
    let t2 = t * t;
    let t3 = t2 * t;
    let v = 0.5
        * ((2.0 * p1)
            + (-p0 + p2) * t
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
    v.max(0.0)
}

fn synthesize_trace(sequence: &[u8], qualities: &[u8]) -> ([Vec<f32>; 4], Vec<f32>) {
    let sample_count = (sequence.len() + 1) * SAMPLES_PER_BASE;
    let mut traces: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0; sample_count]);
    let peaks = (0..sequence.len())
        .map(|i| (i as f32 + 0.5) * SAMPLES_PER_BASE as f32)
        .collect::<Vec<_>>();

    for sample in 0..sample_count {
        let position = sample as f32 / SAMPLES_PER_BASE as f32;
        let center = position.floor() as isize;
        for offset in -2..=2 {
            let base_index = center + offset;
            if base_index < 0 || base_index >= sequence.len() as isize {
                continue;
            }
            let index = base_index as usize;
            let distance = position - (index as f32 + 0.5);
            let width = 0.23 + 0.018 * ((index * 17) % 5) as f32;
            let gaussian = (-distance * distance / (2.0 * width * width)).exp();
            let quality = qualities.get(index).copied().unwrap_or(34) as f32;
            let amplitude = 0.58 + quality.min(45.0) / 110.0;
            if let Some(channel) = channel_for_base(sequence[index]) {
                traces[channel][sample] += gaussian * amplitude;
            }
            for channel in 0..4 {
                if Some(channel) != channel_for_base(sequence[index]) {
                    let noise = ((index * 31 + channel * 47 + 11) % 29) as f32 / 29.0;
                    traces[channel][sample] += gaussian * (0.006 + noise * 0.022);
                }
            }
        }
        let baseline = 0.006 + 0.002 * (sample as f32 * 0.09).sin();
        for (channel, trace) in traces.iter_mut().enumerate() {
            let ripple = 0.0015 * (sample as f32 * (0.19 + channel as f32 * 0.021)).sin();
            trace[sample] = (trace[sample] + baseline + ripple).max(0.0);
        }
    }
    (traces, peaks)
}
