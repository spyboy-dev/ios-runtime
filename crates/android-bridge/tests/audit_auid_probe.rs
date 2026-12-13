//! Audit-uid probe: an unset audit uid reads -1 through
//! `getauid`, `getaudit_addr` word 0, and the
//! `TASK_AUDIT_TOKEN` token; `setauid` round-trips as
//! root, refuses non-root with `EPERM`, and both calls
//! refuse a NULL/bad pointer with `EFAULT`. The token
//! flavor reports count 0 under an 8-word capacity.

use darwin_kernel::audit_auid::{
    ProcessAuditState, AU_DEFAUDITID, EFAULT, EPERM, TASK_AUDIT_TOKEN,
};
use darwin_kernel::files::GuestFdTable;
use darwin_kernel::round5::{IpcArgs5, IpcBatch5};
use darwin_kernel::{DarwinCompat, DarwinError, DarwinLayer};

fn errno_of<T>(result: Result<T, DarwinError>) -> i32 {
    match result {
        Err(DarwinError::SystemCall { errno, .. }) => errno,
        Err(other) => panic!("expected errno error, got {other:?}"),
        Ok(_) => panic!("expected errno error, got Ok"),
    }
}

#[test]
fn audit_auid_probe() {
    // Unset: -1 in every surface.
    let mut state = ProcessAuditState::new();
    assert_eq!(state.auid(), -1);
    let mut out = 123u32;
    state.getauid(Some(&mut out)).unwrap();
    assert_eq!(out, AU_DEFAUDITID);
    assert_eq!(state.auditinfo_addr_words()[0], AU_DEFAUDITID);
    let mut token = [0u32; 8];
    assert_eq!(state.task_audit_token(8, &mut token), 8);
    assert_eq!(token[0], AU_DEFAUDITID);
    println!("unset auid=-1 (getauid, getaudit_addr word0, token word0)");

    // Non-root setauid: EPERM, state untouched.
    assert_eq!(errno_of(state.setauid(Some(&777))), EPERM);
    assert_eq!(state.auid(), -1);

    // NULL/bad pointers: EFAULT.
    assert_eq!(errno_of(state.getauid(None)), EFAULT);
    assert_eq!(errno_of(state.setauid(None)), EFAULT);
    assert_eq!(errno_of(state.getaudit_addr(None)), EFAULT);
    assert_eq!(errno_of(state.getauid_at(0)), EFAULT);
    assert_eq!(errno_of(state.getauid_at(0x1002)), EFAULT);

    // Root round-trip, then the token carries the real auid.
    state.euid = 0;
    state.setauid(Some(&777)).unwrap();
    state.getauid(Some(&mut out)).unwrap();
    assert_eq!(out, 777);
    assert_eq!(state.auditinfo_addr_words()[0], 777);
    println!("root setauid/getauid round-trip auid=777");

    // Capacity rule: under 8 words, count 0 and no writes.
    for capacity in [0usize, 7] {
        let mut buf = [0xdead_beefu32; 8];
        assert_eq!(state.task_audit_token(capacity, &mut buf), 0);
        assert_eq!(buf, [0xdead_beef; 8]);
    }
    // Word order: auid, euid, egid, ruid, rgid, pid, asid,
    // pidversion.
    let mut buf = [0u32; 8];
    assert_eq!(
        state
            .task_info_flavor(TASK_AUDIT_TOKEN, 8, &mut buf)
            .unwrap(),
        8
    );
    assert_eq!(buf, [777, 0, 20, 501, 20, 1, 0, 1]);
    println!("TASK_AUDIT_TOKEN capacity<8 count=0, words={buf:?}");

    // Batch dispatch 353/354/357 carries the same rules.
    let mut batch = IpcBatch5::new();
    let mut table = GuestFdTable::new();
    assert_eq!(
        batch
            .dispatch(&mut table, 353, &IpcArgs5::default())
            .unwrap(),
        -1
    );
    assert_eq!(
        batch
            .dispatch(&mut table, 357, &IpcArgs5::default())
            .unwrap(),
        -1
    );
    assert_eq!(batch.getaudit_addr_words()[0], AU_DEFAUDITID);
    let null_ptr = IpcArgs5 {
        audit_ptr: Some(0),
        ..IpcArgs5::default()
    };
    assert_eq!(errno_of(batch.dispatch(&mut table, 353, &null_ptr)), EFAULT);
    assert_eq!(
        errno_of(batch.dispatch(
            &mut table,
            354,
            &IpcArgs5 {
                value: 777,
                ..IpcArgs5::default()
            }
        )),
        EPERM
    );
    batch.set_process_euid(0);
    batch
        .dispatch(
            &mut table,
            354,
            &IpcArgs5 {
                value: 777,
                ..IpcArgs5::default()
            },
        )
        .unwrap();
    assert_eq!(
        batch
            .dispatch(&mut table, 353, &IpcArgs5::default())
            .unwrap(),
        777
    );
    assert_eq!(
        batch
            .dispatch(&mut table, 357, &IpcArgs5::default())
            .unwrap(),
        777
    );
    println!("dispatch 353/354/357: unset -1, EFAULT null, EPERM non-root, root 777");

    // Guest-pointer syscall dispatch: NULL is EFAULT, an
    // unmapped address is EFAULT, non-root setauid EPERM
    // once the pointer itself is readable is covered by
    // the core checks above.
    let mut layer = DarwinLayer::new();
    assert_eq!(errno_of(layer.syscall(353, &[0])), EFAULT);
    assert_eq!(errno_of(layer.syscall(354, &[0])), EFAULT);
    assert_eq!(errno_of(layer.syscall(357, &[0])), EFAULT);
    assert_eq!(errno_of(layer.syscall(353, &[0x1000_0000])), EFAULT);
    assert_eq!(layer.audit_state().auid(), -1);
    let mut buf = [0u32; 8];
    assert_eq!(
        layer
            .task_info_flavor(TASK_AUDIT_TOKEN, 7, &mut buf)
            .unwrap(),
        0
    );
    assert_eq!(
        layer
            .task_info_flavor(TASK_AUDIT_TOKEN, 8, &mut buf)
            .unwrap(),
        8
    );
    assert_eq!(buf[0], AU_DEFAUDITID);
    println!("DarwinLayer syscall 353/354/357 null+unmapped EFAULT, token word0=-1");
}
