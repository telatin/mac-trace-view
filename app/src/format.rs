use crate::model::{channel_for_base, SequenceDocument, TraceSource};
use std::path::Path;

pub fn open_path(path: &Path) -> Result<SequenceDocument, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("Could not read the file: {error}"))?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled sequence")
        .to_owned();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if bytes.starts_with(b"ABIF") {
        parse_ab1(name, &bytes)
    } else if bytes.starts_with(b".scf") {
        parse_scf(name, &bytes)
    } else if matches!(extension.as_str(), "ab1" | "abi" | "scf") {
        Err("This file does not have a recognized ABIF or SCF header.".to_owned())
    } else {
        parse_text(name, &extension, &bytes)
    }
}

fn parse_text(name: String, extension: &str, bytes: &[u8]) -> Result<SequenceDocument, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| "Text sequences must be UTF-8 or ASCII.".to_owned())?;
    let is_fastq = matches!(extension, "fastq" | "fq") || text.trim_start().starts_with('@');
    let mut sequence = Vec::new();
    let mut qualities = Vec::new();
    if is_fastq {
        let mut lines = text.lines();
        while let Some(header) = lines.next() {
            if !header.starts_with('@') {
                continue;
            }
            let mut read = Vec::new();
            for line in lines.by_ref() {
                if line.starts_with('+') {
                    break;
                }
                read.extend(line.bytes().filter(|base| base.is_ascii_alphabetic()));
            }
            let mut quality_line = String::new();
            while quality_line.len() < read.len() {
                let Some(line) = lines.next() else { break };
                quality_line.push_str(line);
            }
            if !read.is_empty() {
                sequence = read;
                qualities = quality_line
                    .bytes()
                    .take(sequence.len())
                    .map(|value| value.saturating_sub(33).min(60))
                    .collect();
                break;
            }
        }
    } else {
        for line in text.lines() {
            if line.starts_with('>') || line.starts_with(';') {
                continue;
            }
            sequence.extend(line.bytes().filter(|base| base.is_ascii_alphabetic()));
        }
    }
    for base in &mut sequence {
        *base = base.to_ascii_uppercase();
        if channel_for_base(*base).is_none() {
            *base = b'N';
        }
    }
    if sequence.is_empty() {
        return Err(
            "No DNA bases were found. Open an AB1, SCF, FASTA, FASTQ, or plain-text sequence."
                .to_owned(),
        );
    }
    if qualities.len() != sequence.len() {
        qualities.clear();
    }
    let format = if is_fastq {
        "FASTQ"
    } else if matches!(extension, "fa" | "fasta") {
        "FASTA"
    } else {
        "TEXT"
    };
    Ok(SequenceDocument::from_sequence(
        name,
        format.to_owned(),
        sequence,
        qualities,
    ))
}

#[derive(Clone, Copy)]
struct AbiEntry {
    number: u32,
    element_size: u16,
    elements: u32,
    data_size: u32,
    data_offset: usize,
    inline_offset: usize,
}

fn be_u16(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| "Unexpected end of file.".to_owned())?;
    Ok(u16::from_be_bytes([slice[0], slice[1]]))
}

fn be_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| "Unexpected end of file.".to_owned())?;
    Ok(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn parse_ab1(name: String, bytes: &[u8]) -> Result<SequenceDocument, String> {
    if bytes.len() < 34 {
        return Err("The ABIF header is incomplete.".to_owned());
    }
    let root = 6;
    let root_entries = be_u32(bytes, root + 12)? as usize;
    let directory = be_u32(bytes, root + 20)? as usize;
    let directory_size = root_entries
        .checked_mul(28)
        .ok_or_else(|| "The ABIF directory is too large.".to_owned())?;
    if directory
        .checked_add(directory_size)
        .is_none_or(|end| end > bytes.len())
    {
        return Err("The ABIF directory points outside the file.".to_owned());
    }
    let mut entries = Vec::new();
    for index in 0..root_entries {
        let offset = directory
            .checked_add(index * 28)
            .ok_or_else(|| "Invalid ABIF directory.".to_owned())?;
        if bytes.get(offset..offset + 28).is_none() {
            break;
        }
        let tag = String::from_utf8_lossy(&bytes[offset..offset + 4]).into_owned();
        entries.push((
            tag,
            AbiEntry {
                number: be_u32(bytes, offset + 4)?,
                element_size: be_u16(bytes, offset + 10)?,
                elements: be_u32(bytes, offset + 12)?,
                data_size: be_u32(bytes, offset + 16)?,
                data_offset: be_u32(bytes, offset + 20)? as usize,
                inline_offset: offset + 20,
            },
        ));
    }
    let get = |tag: &str, number: u32| -> Option<AbiEntry> {
        entries
            .iter()
            .find(|(name, entry)| name == tag && entry.number == number)
            .map(|(_, entry)| *entry)
    };
    let data = |entry: AbiEntry| -> Result<&[u8], String> {
        let start = if entry.data_size <= 4 {
            entry.inline_offset
        } else {
            entry.data_offset
        };
        bytes
            .get(start..start + entry.data_size as usize)
            .ok_or_else(|| "An ABIF data block points outside the file.".to_owned())
    };
    let pick = |tag: &str| -> Option<AbiEntry> { get(tag, 1).or_else(|| get(tag, 2)) };
    let base_entry =
        pick("PBAS").ok_or_else(|| "This ABIF file has no base calls (PBAS).".to_owned())?;
    let mut sequence = data(base_entry)?
        .iter()
        .copied()
        .filter(|base| base.is_ascii_alphabetic())
        .map(|base| {
            let base = base.to_ascii_uppercase();
            if channel_for_base(base).is_some() {
                base
            } else {
                b'N'
            }
        })
        .collect::<Vec<_>>();
    if sequence.is_empty() {
        return Err("The ABIF base-call sequence is empty.".to_owned());
    }
    let qualities = if let Some(entry) = pick("PCON") {
        data(entry)?
            .iter()
            .copied()
            .take(sequence.len())
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let peak_positions = if let Some(entry) = pick("PLOC") {
        let raw = data(entry)?;
        (0..entry.elements.min(sequence.len() as u32) as usize)
            .filter_map(|index| {
                raw.get(index * 2..index * 2 + 2)
                    .map(|pair| u16::from_be_bytes([pair[0], pair[1]]) as f32)
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let order_entry =
        pick("FWO_").ok_or_else(|| "This ABIF file has no dye order (FWO_).".to_owned())?;
    let order = data(order_entry)?.to_vec();
    let mut traces: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::new());
    for dye_index in 0..4 {
        let Some(&base) = order.get(dye_index) else {
            continue;
        };
        let Some(channel) = channel_for_base(base) else {
            continue;
        };
        let entry = get("DATA", 9 + dye_index as u32).or_else(|| get("DATA", 1 + dye_index as u32));
        if let Some(entry) = entry {
            let raw = data(entry)?;
            traces[channel] = match entry.element_size {
                1 => raw.iter().map(|&value| value as f32).collect(),
                2 => raw
                    .chunks_exact(2)
                    .map(|pair| i16::from_be_bytes([pair[0], pair[1]]).max(0) as f32)
                    .collect(),
                4 => raw
                    .chunks_exact(4)
                    .map(|quad| {
                        i32::from_be_bytes([quad[0], quad[1], quad[2], quad[3]]).max(0) as f32
                    })
                    .collect(),
                _ => return Err("Unsupported ABIF trace sample width.".to_owned()),
            };
        }
    }
    let trace_len = traces.iter().map(Vec::len).max().unwrap_or(0);
    if trace_len == 0 {
        return Err("This ABIF file has base calls but no readable trace channels.".to_owned());
    }
    for channel in 0..4 {
        if traces[channel].len() != trace_len {
            let original = traces[channel].clone();
            traces[channel] = (0..trace_len)
                .map(|index| {
                    let position = index as f32 * original.len().saturating_sub(1) as f32
                        / trace_len.saturating_sub(1).max(1) as f32;
                    crate::model::sample_trace(&original, position)
                })
                .collect();
        }
    }
    let peaks = if peak_positions.len() == sequence.len() {
        peak_positions
    } else {
        (0..sequence.len())
            .map(|index| {
                index as f32 * trace_len.saturating_sub(1) as f32
                    / sequence.len().saturating_sub(1).max(1) as f32
            })
            .collect()
    };
    sequence.truncate(peaks.len());
    Ok(SequenceDocument::new(
        name,
        "AB1".to_owned(),
        sequence,
        qualities,
        traces,
        peaks,
        TraceSource::Embedded,
    ))
}

fn parse_scf(name: String, bytes: &[u8]) -> Result<SequenceDocument, String> {
    if bytes.len() < 128 {
        return Err("The SCF header is incomplete.".to_owned());
    }
    let samples = be_u32(bytes, 4)? as usize;
    let samples_offset = be_u32(bytes, 8)? as usize;
    let bases = be_u32(bytes, 12)? as usize;
    let bases_offset = be_u32(bytes, 24)? as usize;
    let version = be_u32(bytes, 36)?;
    let sample_size = be_u32(bytes, 40)? as usize;
    if !matches!(sample_size, 1 | 2) {
        return Err("Unsupported SCF sample width.".to_owned());
    }
    if samples == 0 || bases == 0 {
        return Err("The SCF file contains no samples or base calls.".to_owned());
    }
    if samples > bytes.len() / (sample_size * 4) || bases > bytes.len() / 4 {
        return Err("The SCF sample or base-call count is larger than the file.".to_owned());
    }
    let read_sample = |index: usize| -> Result<i32, String> {
        let offset = samples_offset + index * sample_size;
        if sample_size == 1 {
            Ok(*bytes
                .get(offset)
                .ok_or_else(|| "Unexpected end of SCF samples.".to_owned())? as i32)
        } else {
            Ok(be_u16(bytes, offset)? as i16 as i32)
        }
    };
    let mut traces: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0; samples]);
    if version >= 0x3300 {
        for channel in 0..4 {
            let mut previous = 0;
            let mut previous_previous = 0;
            for index in 0..samples {
                let delta = read_sample(channel * samples + index)?;
                let value = delta + 2 * previous - previous_previous;
                traces[channel][index] = value.max(0) as f32;
                previous_previous = previous;
                previous = value;
            }
        }
    } else {
        let mut previous = [0_i32; 4];
        for index in 0..samples {
            for channel in 0..4 {
                let delta = read_sample(index * 4 + channel)?;
                previous[channel] += delta;
                traces[channel][index] = previous[channel].max(0) as f32;
            }
        }
    }
    let mut sequence = vec![b'N'; bases];
    let mut qualities = vec![0_u8; bases];
    let mut peaks = vec![0.0_f32; bases];
    if version >= 0x3300 {
        let probabilities = bases_offset + bases * 4;
        let calls = bases_offset + bases * 8;
        for index in 0..bases {
            peaks[index] = be_u32(bytes, bases_offset + index * 4)? as f32;
            let base_offset = calls + index;
            sequence[index] = *bytes
                .get(base_offset)
                .ok_or_else(|| "Unexpected end of SCF base calls.".to_owned())?;
            let mut best = 0;
            for channel in 0..4 {
                let offset = probabilities + channel * bases + index;
                best = best.max(
                    *bytes
                        .get(offset)
                        .ok_or_else(|| "Unexpected end of SCF qualities.".to_owned())?,
                );
            }
            qualities[index] = best;
        }
    } else {
        for index in 0..bases {
            let offset = bases_offset + index * 12;
            peaks[index] = be_u32(bytes, offset)? as f32;
            let record = bytes
                .get(offset + 4..offset + 12)
                .ok_or_else(|| "Unexpected end of SCF base records.".to_owned())?;
            qualities[index] = record[..4].iter().copied().max().unwrap_or(0);
            sequence[index] = record[4];
        }
    }
    for base in &mut sequence {
        *base = base.to_ascii_uppercase();
        if channel_for_base(*base).is_none() {
            *base = b'N';
        }
    }
    Ok(SequenceDocument::new(
        name,
        "SCF".to_owned(),
        sequence,
        qualities,
        traces,
        peaks,
        TraceSource::Embedded,
    ))
}
