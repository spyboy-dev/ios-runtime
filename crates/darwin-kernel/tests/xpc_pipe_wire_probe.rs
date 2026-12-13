//! Probe gate for the xpc pipe wire core (round 87,
//! LiveSimBooter oracle): native marker round-trip,
//! simulator marker handling, unknown marker/version
//! refusal, receive flags, retry bound exhaustion.

use darwin_kernel::xpc_pipe::*;
use std::collections::VecDeque;

fn frame_with(version: u32, marker: u32, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&marker.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    out
}

#[test]
fn native_marker_round_trip() {
    let frame = encode_frame(b"check-in");
    let header = parse_header(&frame).unwrap();
    assert_eq!(header.version, 5);
    assert_eq!(header.marker, 0x4058_5043);
    assert_eq!(header.body_len, 8);
    assert_eq!(header.encode().as_slice(), &frame[..PIPE_HEADER_LEN]);

    let mut queue = VecDeque::from([frame]);
    let (header, body) = pipe_receive(
        &mut queue,
        PipeReceive {
            port: 0x103,
            flags: 0,
        },
    )
    .unwrap()
    .unwrap();
    assert_eq!(header.marker, NATIVE_GRAPH_MARKER);
    assert_eq!(body, b"check-in");
    assert!(queue.is_empty());
    // Empty queue is Ok(None), not an error.
    assert_eq!(
        pipe_receive(
            &mut queue,
            PipeReceive {
                port: 0x103,
                flags: 0
            }
        )
        .unwrap(),
        None
    );
}

#[test]
fn simulator_marker_refused_strict_translated_explicit() {
    let frame = frame_with(5, 0x7870_633f, b"sim");
    // Strict native parse refuses, naming the marker.
    let err = parse_header(&frame).unwrap_err();
    assert_eq!(
        err,
        XpcPipeError::SimulatorGraphMarker {
            marker: 0x7870_633f
        }
    );
    assert!(err.to_string().contains("0x7870633f"), "{err}");
    // Explicit translation normalizes and reports itself.
    let translated = parse_header_translating(&frame).unwrap();
    assert!(translated.translated_from_simulator);
    assert_eq!(translated.header.marker, NATIVE_GRAPH_MARKER);
    assert_eq!(translated.header.version, 5);
    // Native frames pass translation unflagged.
    let native = parse_header_translating(&encode_frame(b"x")).unwrap();
    assert!(!native.translated_from_simulator);
    // A simulator frame in a queue is refused and stays queued.
    let mut queue = VecDeque::from([frame]);
    assert!(pipe_receive(&mut queue, PipeReceive { port: 7, flags: 0 }).is_err());
    assert_eq!(queue.len(), 1);
}

#[test]
fn unknown_marker_and_version_refused_typed() {
    let err = parse_header(&frame_with(5, 0xdead_beef, b"")).unwrap_err();
    assert_eq!(
        err,
        XpcPipeError::UnknownGraphMarker {
            marker: 0xdead_beef
        }
    );
    assert!(err.to_string().contains("0xdeadbeef"), "{err}");
    // Translation does not rescue an unknown marker.
    assert_eq!(
        parse_header_translating(&frame_with(5, 0xdead_beef, b"")).unwrap_err(),
        err
    );
    // Same marker, wrong version: version equality is checked
    // separately from the marker.
    let err = parse_header(&frame_with(6, NATIVE_GRAPH_MARKER, b"")).unwrap_err();
    assert_eq!(err, XpcPipeError::UnknownWireVersion { version: 6 });
    assert!(err.to_string().contains('6'), "{err}");
    // Truncation and length disagreement are typed too.
    assert_eq!(
        parse_header(&[5, 0, 0]).unwrap_err(),
        XpcPipeError::TruncatedHeader { got: 3 }
    );
    let mut lying = encode_frame(b"abc");
    lying[8] = 9;
    assert_eq!(
        parse_header(&lying).unwrap_err(),
        XpcPipeError::BodyLengthMismatch {
            declared: 9,
            actual: 3
        }
    );
}

#[test]
fn receive_shape_flags_and_port_validated() {
    // flags 0 is the oracle use and validates.
    assert!(PipeReceive {
        port: 0x103,
        flags: 0
    }
    .validate()
    .is_ok());
    // Any nonzero flag bit is refused naming the value, not
    // silently ignored.
    let err = PipeReceive {
        port: 0x103,
        flags: 0x2,
    }
    .validate()
    .unwrap_err();
    assert_eq!(err, XpcPipeError::UnknownReceiveFlags { flags: 0x2 });
    assert!(err.to_string().contains("0x00000002"), "{err}");
    // MACH_PORT_NULL is not a receive port.
    assert_eq!(
        PipeReceive { port: 0, flags: 0 }.validate().unwrap_err(),
        XpcPipeError::NullPort
    );
    // Validation runs before the queue is touched.
    let mut queue = VecDeque::from([encode_frame(b"m")]);
    assert!(pipe_receive(&mut queue, PipeReceive { port: 1, flags: 1 }).is_err());
    assert_eq!(queue.len(), 1);
}

#[test]
fn check_in_retry_bound_exhausts() {
    assert_eq!(
        CheckInRetry::new(0).unwrap_err(),
        XpcPipeError::ZeroRetryBudget
    );
    let mut retry = CheckInRetry::new(3).unwrap();
    assert_eq!(retry.remaining(), 3);
    assert_eq!(retry.try_attempt().unwrap(), 1);
    assert_eq!(retry.try_attempt().unwrap(), 2);
    assert!(!retry.exhausted());
    assert_eq!(retry.try_attempt().unwrap(), 3);
    assert!(retry.exhausted());
    assert_eq!(retry.remaining(), 0);
    // Past the bound: typed exhaustion, no wrap, no reset.
    let err = retry.try_attempt().unwrap_err();
    assert_eq!(
        err,
        XpcPipeError::CheckInRetriesExhausted { max_attempts: 3 }
    );
    assert!(err.to_string().contains('3'), "{err}");
    assert_eq!(retry.try_attempt().unwrap_err(), err);
    // Reset (successful check-in / fresh launch) restores it.
    retry.reset();
    assert_eq!(retry.try_attempt().unwrap(), 1);
}
