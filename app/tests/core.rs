#[path = "../src/format.rs"]
mod format;
#[path = "../src/model.rs"]
mod model;
#[path = "../src/recent.rs"]
mod recent;

use model::{SequenceDocument, TraceSource};
use std::path::PathBuf;

fn test_file(name: &str, contents: &[u8]) -> PathBuf {
    let directory = PathBuf::from("target/test-data");
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join(name);
    std::fs::write(&path, contents).unwrap();
    path
}

#[test]
fn editing_tracks_only_changed_calls() {
    let mut document = SequenceDocument::from_sequence(
        "read".to_owned(),
        "FASTA".to_owned(),
        b"ACGTN".to_vec(),
        vec![40; 5],
    );
    document.set_base(0, b'C');
    assert_eq!(document.sequence_string(), "CCGTN");
    assert!(document.edited.contains(&0));
    document.set_base(0, b'A');
    assert!(document.edited.is_empty());
}

#[test]
fn reverse_complement_reverses_calls_and_quality() {
    let mut document = SequenceDocument::from_sequence(
        "read".to_owned(),
        "FASTA".to_owned(),
        b"ACGTN".to_vec(),
        vec![10, 20, 30, 40, 50],
    );
    document.reverse_complement();
    assert_eq!(document.sequence_string(), "NACGT");
    assert_eq!(document.qualities, vec![50, 40, 30, 20, 10]);
    assert_eq!(document.peaks.len(), 5);
}

#[test]
fn fasta_and_ambiguous_bases_are_loaded() {
    let path = test_file("read.fasta", b">example read\nACGTN\nRY-acgt\n");
    let document = format::open_path(&path).unwrap();
    assert_eq!(document.sequence_string(), "ACGTNNNACGT");
    assert_eq!(document.source, TraceSource::Estimated);
    assert!(document.qualities.is_empty());
    assert!(document.fasta().contains("length=11"));
    assert_eq!(document.csv().lines().count(), 12);
}

#[test]
fn fastq_decodes_phred_quality() {
    let path = test_file("read.fastq", b"@read one\nACGT\n+\n!5+I\n");
    let document = format::open_path(&path).unwrap();
    assert_eq!(document.sequence_string(), "ACGT");
    assert_eq!(document.qualities, vec![0, 20, 10, 40]);
}

#[test]
fn incomplete_binary_file_returns_an_error() {
    let path = test_file("broken.ab1", b"ABIF\x00");
    assert!(format::open_path(&path).is_err());
    let path = test_file("broken.scf", b".scf\x00");
    assert!(format::open_path(&path).is_err());
}

fn put_u16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
}

fn put_u32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
}

fn abi_directory(
    bytes: &mut [u8],
    offset: usize,
    tag: &[u8; 4],
    number: u32,
    size: u16,
    count: u32,
    data: &[u8],
    data_offset: &mut usize,
) {
    bytes[offset..offset + 4].copy_from_slice(tag);
    put_u32(bytes, offset + 4, number);
    put_u32(bytes, offset + 8, 0);
    put_u16(bytes, offset + 10, size);
    put_u32(bytes, offset + 12, count);
    put_u32(bytes, offset + 16, data.len() as u32);
    if data.len() <= 4 {
        bytes[offset + 20..offset + 20 + data.len()].copy_from_slice(data);
    } else {
        put_u32(bytes, offset + 20, *data_offset as u32);
        bytes[*data_offset..*data_offset + data.len()].copy_from_slice(data);
        *data_offset += data.len();
    }
    put_u32(bytes, offset + 24, 0);
}

#[test]
fn minimal_abif_trace_is_decoded() {
    let sequence = b"ACGT";
    let quality = [40, 35, 30, 25];
    let locations = [4_u16, 16, 28, 40]
        .into_iter()
        .flat_map(u16::to_be_bytes)
        .collect::<Vec<_>>();
    let mut raw_traces = Vec::new();
    for channel in 0..4 {
        let mut trace = vec![0_u8; 90];
        for (index, &peak) in [4_usize, 16, 28, 40].iter().enumerate() {
            trace[peak * 2] = if index == channel { 100 } else { 3 };
            trace[peak * 2 + 1] = 0;
        }
        raw_traces.push(trace);
    }
    let mut bytes = vec![0_u8; 2048];
    bytes[..4].copy_from_slice(b"ABIF");
    bytes[6..10].copy_from_slice(b"tdir");
    put_u32(&mut bytes, 10, 1);
    put_u16(&mut bytes, 16, 28);
    put_u32(&mut bytes, 18, 8);
    put_u32(&mut bytes, 22, 224);
    put_u32(&mut bytes, 26, 128);
    let mut data_offset = 352;
    abi_directory(
        &mut bytes,
        128,
        b"PBAS",
        1,
        1,
        4,
        sequence,
        &mut data_offset,
    );
    abi_directory(
        &mut bytes,
        156,
        b"PCON",
        1,
        1,
        4,
        &quality,
        &mut data_offset,
    );
    abi_directory(
        &mut bytes,
        184,
        b"PLOC",
        1,
        2,
        4,
        &locations,
        &mut data_offset,
    );
    abi_directory(&mut bytes, 212, b"FWO_", 1, 1, 4, b"ACGT", &mut data_offset);
    for channel in 0..4 {
        abi_directory(
            &mut bytes,
            240 + channel * 28,
            b"DATA",
            9 + channel as u32,
            2,
            45,
            &raw_traces[channel],
            &mut data_offset,
        );
    }
    let path = test_file("synthetic.ab1", &bytes);
    let document = format::open_path(&path).unwrap();
    assert_eq!(document.sequence_string(), "ACGT");
    assert_eq!(document.qualities, quality);
    assert_eq!(document.peaks, vec![4.0, 16.0, 28.0, 40.0]);
    assert_eq!(document.source, TraceSource::Embedded);
    assert_eq!(document.signal_at_base(0)[model::A], 1.0);
    assert!(document.signal_at_base(0)[model::C] < 0.1);
}

#[test]
fn minimal_scf_v3_trace_is_decoded() {
    let samples = 8_u32;
    let bases = 2_u32;
    let samples_offset = 128_u32;
    let bases_offset = samples_offset + samples * 4 * 2;
    let mut bytes = vec![0_u8; 256];
    bytes[..4].copy_from_slice(b".scf");
    put_u32(&mut bytes, 4, samples);
    put_u32(&mut bytes, 8, samples_offset);
    put_u32(&mut bytes, 12, bases);
    put_u32(&mut bytes, 24, bases_offset);
    put_u32(&mut bytes, 36, 0x3300);
    put_u32(&mut bytes, 40, 2);
    put_u32(&mut bytes, bases_offset as usize, 0);
    put_u32(&mut bytes, bases_offset as usize + 4, 7);
    let probability_offset = bases_offset as usize + bases as usize * 4;
    bytes[probability_offset] = 40;
    bytes[probability_offset + bases as usize * 3 + 1] = 35;
    let call_offset = bases_offset as usize + bases as usize * 8;
    bytes[call_offset..call_offset + 2].copy_from_slice(b"AT");
    let path = test_file("synthetic.scf", &bytes);
    let document = format::open_path(&path).unwrap();
    assert_eq!(document.sequence_string(), "AT");
    assert_eq!(document.qualities, vec![40, 35]);
    assert_eq!(document.peaks, vec![0.0, 7.0]);
    assert_eq!(document.source, TraceSource::Embedded);
}

#[test]
fn plain_sequence_rejects_empty_input() {
    let path = test_file("empty.txt", b">header only\n123\n");
    assert!(format::open_path(&path).is_err());
}

#[test]
fn spline_sampling_and_span_metrics_work() {
    let trace = vec![0.0, 0.2, 0.8, 1.0, 0.7, 0.1, 0.0];
    let mid = model::sample_trace(&trace, 2.5);
    assert!(mid > 0.8 && mid <= 1.08);
    assert!(model::sample_trace(&trace, -5.0) >= 0.0);

    let document = SequenceDocument::from_sequence(
        "span".to_owned(),
        "FASTQ".to_owned(),
        b"ATGCGCAA".to_vec(),
        vec![20, 30, 40, 40, 30, 20, 10, 10],
    );
    assert_eq!(document.slice_string(1..6), "TGCGC");
    assert!((document.gc_fraction(1..6) - 0.8).abs() < 1e-5);
    assert!((document.mean_quality_in(1..6).unwrap() - 32.0).abs() < 1e-5);
}

#[test]
fn outlier_dye_spike_does_not_crush_normal_peaks() {
    let n_bases = 80;
    let samples_per = 12;
    let total_samples = n_bases * samples_per + 24;
    let mut traces = [
        vec![0.0_f32; total_samples],
        vec![0.0_f32; total_samples],
        vec![0.0_f32; total_samples],
        vec![0.0_f32; total_samples],
    ];
    let mut seq = Vec::with_capacity(n_bases);
    let mut peaks = Vec::with_capacity(n_bases);
    for i in 0..n_bases {
        let ch = i % 4;
        seq.push(model::BASES[ch]);
        let pos = i * samples_per + 6;
        peaks.push(pos as f32);
        // Normal real peaks around amplitude ~220
        traces[ch][pos] = 220.0;
    }
    // Simulate a massive 15,000-unit dye blob / saturation spike near the start
    traces[model::G][3] = 15_000.0;
    traces[model::A][6] = 12_000.0;

    let doc = SequenceDocument::new(
        "dye_blob.ab1".to_owned(),
        "ABIF".to_owned(),
        seq,
        vec![35; n_bases],
        traces,
        peaks,
        TraceSource::Embedded,
    );

    // Mid-read normal peaks should stand near ~55%–100% height rather than ~1.5%
    let mid_signal = doc.signal_at_base(40)[40 % 4];
    assert!(
        mid_signal > 0.55 && mid_signal <= 1.2,
        "Expected balanced mid-read peak height, got {mid_signal}"
    );

    // Local scale for a low-amplitude tail region boosts visibility cleanly
    let local_gain = doc.local_scale_for_range(20..60);
    assert!(local_gain >= 0.45 && local_gain <= 5.0);
}

#[test]
fn recent_files_keeps_ten_most_recent_without_duplicates_and_persists() {
    let storage = PathBuf::from("target/test-data/recent_files_test.txt");
    let _ = std::fs::remove_file(&storage);
    let mut recents = recent::RecentFiles::load_from(&storage);
    assert!(recents.is_empty());

    let mut created = Vec::new();
    for index in 0..12 {
        let p = test_file(&format!("sample_{index:02}.fasta"), b">r\nACGT\n");
        recents.record(&p);
        created.push(std::fs::canonicalize(&p).unwrap_or(p));
    }

    assert_eq!(recents.len(), 10);
    // Most recent (11) should be first; oldest two (0 and 1) should have dropped off
    assert_eq!(recents.entries()[0], created[11]);
    assert_eq!(recents.entries()[9], created[2]);

    // Re-opening sample_05 moves it to index 0 without duplicating
    recents.record(&created[5]);
    assert_eq!(recents.len(), 10);
    assert_eq!(recents.entries()[0], created[5]);
    assert_eq!(recents.entries()[1], created[11]);

    // Reloading from disk preserves the exact 10-item order
    let reloaded = recent::RecentFiles::load_from(&storage);
    assert_eq!(reloaded.entries(), recents.entries());

    // Clearing empties both memory and disk
    let mut cleared = reloaded;
    cleared.clear();
    assert!(cleared.is_empty());
    assert!(recent::RecentFiles::load_from(&storage).is_empty());
}
