use eingabe::input_config::InputConfig;
use eingabe::input_keys::parse_key_code;
use eingabe::input_queue::InputQueues;
use eingabe::line_splitter::PortLineSplitter;

#[test]
fn standardtabelle_enthaelt_modi_und_ereignisse() {
    let mut c = InputConfig::new();
    eingabe::input_defaults::load_defaults(&mut c);
    assert!(!c.modes.is_empty());
    assert!(c.events.len() > 1);
}

#[test]
fn tastennamen() {
    assert_eq!(parse_key_code(b"a"), b'A' as u32);
    assert_eq!(parse_key_code(b""), 0);
    assert_eq!(parse_key_code(b"kein_name_xyz"), 0);
}

#[test]
fn warteschlange_ruft_in_reihenfolge() {
    let mut q = InputQueues::default();
    q.clear_queues();
    q.process_glide_computer(3);
    q.process_glide_computer(4);
    let mut gesehen = Vec::new();
    q.do_queued_events(|g| gesehen.push(g), |_| {});
    assert_eq!(gesehen, vec![3, 4]);
}

#[test]
fn zerleger_liefert_zeile() {
    let mut s = PortLineSplitter::default();
    let mut zeilen = Vec::new();
    assert!(s.data_received(b"abc\r\ndef", |z| {
        zeilen.push(z.to_vec());
        true
    }));
    assert_eq!(zeilen, vec![b"abc".to_vec()]);
}
