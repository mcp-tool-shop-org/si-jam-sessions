//! Deterministic seed-corpus regression suite exercising the same SMF, receipt,
//! licence-statement, and wire-protocol decoders targeted by `fuzz/fuzz_targets/fuzz_target_1.rs`.

use law::wire::{
    CONTAINER_MAGIC, ContainerFile, FRAMES_MAGIC, FRAMES_VERSION, SCORE_MAGIC, TAKE_MAGIC,
    WIRE_VERSION, decode_container, decode_frames, decode_score, decode_take, encode_container,
    encode_frames, encode_score, encode_take,
};
use law::{Law, ScoreNoteId, TakeNote};
use provenance::{Media, Receipt, statements};

const ENTERTAINER_RECEIPT: &[u8] = include_bytes!("../../../scores/entertainer/receipt.json");
const ENTERTAINER_LY: &[u8] = include_bytes!("../../../scores/entertainer/entertainer.ly");
const ENTERTAINER_MID: &[u8] = include_bytes!("../../../scores/entertainer/entertainer.mid");

fn exercise_all_parsers(data: &[u8]) {
    if let Ok(score) = ingest::ingest_smf(data) {
        score
            .validate()
            .expect("ingested SMF must satisfy score-model invariants");
        let _ = Law::load(&score);
    }

    if let Ok(receipt) = Receipt::from_json(data) {
        let canonical = receipt.to_canonical();
        let decoded = Receipt::from_canonical(&canonical)
            .expect("canonical receipt encoding must round-trip");
        assert_eq!(decoded, receipt);
    }
    if let Ok(receipt) = Receipt::from_canonical(data) {
        let reencoded = receipt.to_canonical();
        assert_eq!(reencoded.as_slice(), data);
    }
    let _ = statements(Media::Lilypond, data);
    let _ = statements(Media::Smf, data);
    if let Ok(text) = core::str::from_utf8(data) {
        let _ = provenance::normalise(text);
    }

    let _ = Law::ingest(data);
    if let Ok(score) = decode_score(data) {
        let _ = score.validate();
        let _ = Law::load(&score);
    }
    let _ = decode_take(data);
    if let Ok(frames) = decode_frames(data) {
        let encoded = encode_frames(&frames).expect("valid decoded frames must re-encode");
        assert_eq!(encoded.as_slice(), data);
    }
}

fn next_u64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

#[test]
fn fuzz_seed_corpus_malformed_and_boundary_inputs() {
    let mut oversized_container = Vec::new();
    oversized_container.extend_from_slice(&CONTAINER_MAGIC);
    oversized_container.extend_from_slice(&WIRE_VERSION.to_le_bytes());
    oversized_container.extend_from_slice(&u32::MAX.to_le_bytes());

    let mut oversized_score = Vec::new();
    oversized_score.extend_from_slice(&SCORE_MAGIC);
    oversized_score.extend_from_slice(&WIRE_VERSION.to_le_bytes());
    oversized_score.extend_from_slice(&480u16.to_le_bytes());
    oversized_score.extend_from_slice(&u32::MAX.to_le_bytes());

    let mut oversized_take = Vec::new();
    oversized_take.extend_from_slice(&TAKE_MAGIC);
    oversized_take.extend_from_slice(&WIRE_VERSION.to_le_bytes());
    oversized_take.extend_from_slice(&u32::MAX.to_le_bytes());

    let mut oversized_frames = Vec::new();
    oversized_frames.extend_from_slice(&FRAMES_MAGIC);
    oversized_frames.extend_from_slice(&FRAMES_VERSION.to_le_bytes());
    oversized_frames.extend_from_slice(&0u64.to_le_bytes());
    oversized_frames.extend_from_slice(&0u64.to_le_bytes());
    oversized_frames.extend_from_slice(&u32::MAX.to_le_bytes());

    // SMPTE 0x8000 division byte regression seed (refused before midly negates i8::MIN).
    let smpte_min_division = [
        b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x80, 0x00, b'M', b'T', b'r', b'k', 0, 0,
        0, 4, 0, 0xFF, 0x2F, 0,
    ];

    let deep_json = vec![b'{'; 128];
    let bad_utf8 = [0xFF, 0xFE, 0xFD, 0x80, 0xC0, 0xAF];

    let seeds: &[&[u8]] = &[
        b"",
        b"\0",
        b"MThd",
        b"RIFF\x10\0\0\0RMID",
        b"SJIN",
        b"SJSC",
        b"SJTK",
        b"SJFR",
        b"SJRC",
        &oversized_container,
        &oversized_score,
        &oversized_take,
        &oversized_frames,
        &smpte_min_division,
        &deep_json,
        &bad_utf8,
    ];

    for seed in seeds {
        exercise_all_parsers(seed);
    }

    assert!(decode_container(&oversized_container).is_err());
    assert!(decode_score(&oversized_score).is_err());
    assert!(decode_take(&oversized_take).is_err());
    assert!(decode_frames(&oversized_frames).is_err());
    assert!(ingest::ingest_smf(&smpte_min_division).is_err());
}

#[test]
fn fuzz_seed_corpus_valid_roundtrips_and_mutations() {
    let receipt = Receipt::from_json(ENTERTAINER_RECEIPT).expect("committed entertainer receipt");
    let canonical_receipt = receipt.to_canonical();

    let container = encode_container(
        ENTERTAINER_RECEIPT,
        &[
            ContainerFile {
                name: "entertainer.ly",
                bytes: ENTERTAINER_LY,
            },
            ContainerFile {
                name: "entertainer.mid",
                bytes: ENTERTAINER_MID,
            },
        ],
    )
    .expect("valid container");

    let ingested = ingest::ingest_smf(ENTERTAINER_MID).expect("committed entertainer SMF");
    let score_wire = encode_score(&ingested).expect("valid score wire");
    let take_wire = encode_take(&[
        TakeNote {
            onset_sample: 24_000,
            pitch: 60,
            velocity: 80,
            cites: Some(ScoreNoteId(0)),
        },
        TakeNote {
            onset_sample: 48_000,
            pitch: 64,
            velocity: 72,
            cites: None,
        },
    ])
    .expect("valid take wire");

    let mut loaded = Law::ingest(&container).expect("admitted container");
    loaded.step().expect("step 1");
    let frames = loaded.frames(0, 0).expect("committed quantum 0 frames");
    let frames_wire = encode_frames(&frames).expect("valid frames wire");

    for valid in [
        ENTERTAINER_RECEIPT,
        ENTERTAINER_LY,
        ENTERTAINER_MID,
        canonical_receipt.as_slice(),
        container.as_slice(),
        score_wire.as_slice(),
        take_wire.as_slice(),
        frames_wire.as_slice(),
    ] {
        exercise_all_parsers(valid);

        // Truncation sweep across header and boundary offsets.
        for cut in [
            0usize,
            1,
            3,
            4,
            7,
            8,
            12,
            16,
            31,
            valid.len().saturating_sub(1),
        ] {
            if cut < valid.len() {
                exercise_all_parsers(&valid[..cut]);
            }
        }

        // Single-byte bit-flip mutations sampled across the payload.
        let step = (valid.len() / 24).max(1);
        let mut idx = 0usize;
        while idx < valid.len() {
            let mut mutated = valid.to_vec();
            mutated[idx] ^= 0xA5;
            exercise_all_parsers(&mutated);
            idx += step;
        }
    }

    // Deterministic pseudo-random byte sweep (512 seeds, lengths 0..=256).
    let mut prng = 0x514A_414D_2026_0007_u64;
    for _ in 0..512 {
        let len = (next_u64(&mut prng) as usize) % 257;
        let mut buf = vec![0u8; len];
        for chunk in buf.chunks_mut(8) {
            let word = next_u64(&mut prng).to_le_bytes();
            chunk.copy_from_slice(&word[..chunk.len()]);
        }
        exercise_all_parsers(&buf);
    }
}
