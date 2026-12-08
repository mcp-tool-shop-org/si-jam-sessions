#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // 1. Standard MIDI File ingestion, score-model validation, and law rescaling.
    if let Ok(score) = ingest::ingest_smf(data) {
        score
            .validate()
            .expect("ingested SMF must satisfy score-model invariants");
        let _ = law::Law::load(&score);
    }

    // 2. Provenance receipt parsers (strict JSON subset + canonical binary round-trip)
    //    and in-file LilyPond / SMF licence extractors.
    if let Ok(receipt) = provenance::Receipt::from_json(data) {
        let canonical = receipt.to_canonical();
        let decoded = provenance::Receipt::from_canonical(&canonical)
            .expect("canonical receipt encoding must round-trip");
        assert_eq!(decoded, receipt);
    }
    if let Ok(receipt) = provenance::Receipt::from_canonical(data) {
        let reencoded = receipt.to_canonical();
        assert_eq!(reencoded.as_slice(), data);
    }
    let _ = provenance::statements(provenance::Media::Lilypond, data);
    let _ = provenance::statements(provenance::Media::Smf, data);
    if let Ok(text) = core::str::from_utf8(data) {
        let _ = provenance::normalise(text);
    }

    // 3. Law wire decoders (SJIN container + full Law::ingest pipeline, SJSC score,
    //    SJTK take, and SJFR frame bijection).
    let _ = law::Law::ingest(data);
    if let Ok(score) = law::wire::decode_score(data) {
        let _ = score.validate();
        let _ = law::Law::load(&score);
    }
    let _ = law::wire::decode_take(data);
    if let Ok(frames) = law::wire::decode_frames(data) {
        let encoded =
            law::wire::encode_frames(&frames).expect("valid decoded frames must re-encode");
        assert_eq!(encoded.as_slice(), data);
    }
});
