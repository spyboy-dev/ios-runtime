//! Set-ID exec standard-descriptor fill.
//!
//! A setuid/setgid image never starts with fd 0, 1, or 2
//! closed: exec fills any closed standard descriptor with a
//! `/dev/null`-equivalent before the image runs, following
//! XNU. Without the fill, the image's first `open()` would
//! land on a standard slot and later stdio writes would go
//! to that file (or reads would come from it) under the
//! elevated identity. A regular (non-set-ID) spawn keeps
//! closed standard slots exactly as the parent left them,
//! so its first `open()` may take a standard slot.
//!
//! The fill runs in spawn planning (`plan_spawn7`) after
//! file actions and close-on-exec processing, so a standard
//! slot closed by an action or dropped by
//! `POSIX_SPAWN_CLOEXEC_DEFAULT` is filled too, while a slot
//! an action opened or dup2'd onto keeps that descriptor.

/// `S_ISUID`: set-user-ID bit of an image's file mode.
pub const S_ISUID: u32 = 0o4000;
/// `S_ISGID`: set-group-ID bit of an image's file mode.
pub const S_ISGID: u32 = 0o2000;

/// The standard descriptors exec guarantees for set-ID
/// images: stdin, stdout, stderr.
pub const STD_FDS: [i32; 3] = [0, 1, 2];

/// Whether an image mode carries setuid or setgid. Other
/// mode bits (permissions, sticky, file type) do not count.
pub fn image_is_set_id(mode: u32) -> bool {
    mode & (S_ISUID | S_ISGID) != 0
}

/// Standard slots absent from `open_fds`, in slot order.
pub fn closed_std_fds(open_fds: &[i32]) -> Vec<i32> {
    STD_FDS
        .iter()
        .copied()
        .filter(|fd| !open_fds.contains(fd))
        .collect()
}

/// Standard slots exec must fill with `/dev/null` for an
/// image of `mode` starting with `open_fds`: every closed
/// standard slot for a set-ID image, none otherwise. Open
/// standard slots are never replaced.
pub fn std_fds_to_fill(mode: u32, open_fds: &[i32]) -> Vec<i32> {
    if image_is_set_id(mode) {
        closed_std_fds(open_fds)
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::GuestFdTable;
    use crate::round7::{
        materialize_spawn7, plan_spawn7, SpawnAction7, SpawnAttrs7, SpawnFdSource7,
    };

    const SETUID_IMAGE: u32 = 0o104755;
    const SETGID_IMAGE: u32 = 0o102755;
    const REGULAR_IMAGE: u32 = 0o100755;

    fn attrs(mode: u32) -> SpawnAttrs7 {
        SpawnAttrs7 {
            image_mode: mode,
            ..Default::default()
        }
    }

    #[test]
    fn setid_closed_std_spawn_fills_all_and_first_open_is_above_stdio() {
        // Parent with every standard slot closed (empty table).
        let mut parent = GuestFdTable::new();
        parent.add_file("/tmp/a.txt", b"alpha");
        for mode in [SETUID_IMAGE, SETGID_IMAGE, SETUID_IMAGE | S_ISGID] {
            let outcome = plan_spawn7(&parent, &[], 100, 0, 200, &[], &attrs(mode)).unwrap();
            assert_eq!(outcome.filled_std_fds, vec![0, 1, 2]);
            assert_eq!(
                outcome.fds,
                vec![
                    (0, SpawnFdSource7::NullFill),
                    (1, SpawnFdSource7::NullFill),
                    (2, SpawnFdSource7::NullFill),
                ]
            );
            let mut child = materialize_spawn7(&parent, &outcome).unwrap();
            assert!(child.is_open(0) && child.is_open(1) && child.is_open(2));
            // Filled slots are /dev/null: reads EOF, writes drop.
            assert_eq!(child.read(0, 4).unwrap(), Vec::<u8>::new());
            assert_eq!(child.write(1, b"x").unwrap(), 1);
            assert_eq!(child.write(2, b"x").unwrap(), 1);
            let first = child.open("/tmp/a.txt", 0).unwrap();
            assert!(first >= 3, "first open landed on std slot {first}");
            assert_eq!(first, 3);
        }
    }

    #[test]
    fn regular_spawn_keeps_closed_std_slots() {
        let mut parent = GuestFdTable::new();
        parent.add_file("/tmp/a.txt", b"alpha");
        for mode in [REGULAR_IMAGE, 0, 0o101755] {
            // 0o101755 carries the sticky bit, not a set-ID bit.
            let outcome = plan_spawn7(&parent, &[], 100, 0, 201, &[], &attrs(mode)).unwrap();
            assert!(outcome.filled_std_fds.is_empty());
            assert!(outcome.fds.is_empty());
            let mut child = materialize_spawn7(&parent, &outcome).unwrap();
            assert!(!child.is_open(0) && !child.is_open(1) && !child.is_open(2));
            assert!(child.std_closed(0) && child.std_closed(1) && child.std_closed(2));
            // Closed slots stay closed until used: the first
            // open takes the lowest one, as on a real exec.
            assert_eq!(child.open("/tmp/a.txt", 0).unwrap(), 0);
            assert_eq!(child.open("/dev/null", 0).unwrap(), 1);
        }
    }

    #[test]
    fn partially_closed_std_fills_only_the_closed_slot() {
        let mut parent = GuestFdTable::new();
        parent.add_file("/tmp/a.txt", b"alpha");
        let fa = parent.open("/tmp/a.txt", 0).unwrap();
        // stdin and stderr dup2'd from the file; stdout (1)
        // left closed.
        let actions = vec![
            SpawnAction7::Dup2 { from: fa, to: 0 },
            SpawnAction7::Dup2 { from: fa, to: 2 },
        ];
        let outcome =
            plan_spawn7(&parent, &[], 100, 0, 202, &actions, &attrs(SETUID_IMAGE)).unwrap();
        assert_eq!(outcome.filled_std_fds, vec![1]);
        assert_eq!(outcome.fds[0], (0, SpawnFdSource7::DupOf(fa)));
        assert_eq!(outcome.fds[1], (1, SpawnFdSource7::NullFill));
        assert_eq!(outcome.fds[2], (2, SpawnFdSource7::DupOf(fa)));
        let mut child = materialize_spawn7(&parent, &outcome).unwrap();
        // Open slots keep their file; only fd 1 is /dev/null.
        assert_eq!(child.read(0, 5).unwrap(), b"alpha");
        assert_eq!(child.write(1, b"discarded").unwrap(), 9);
        let first = child.open("/tmp/a.txt", 0).unwrap();
        assert!(first >= 3, "first open landed on std slot {first}");

        // Same shape without set-ID: fd 1 stays closed and
        // the first open takes it.
        let outcome =
            plan_spawn7(&parent, &[], 100, 0, 203, &actions, &attrs(REGULAR_IMAGE)).unwrap();
        assert!(outcome.filled_std_fds.is_empty());
        let mut child = materialize_spawn7(&parent, &outcome).unwrap();
        assert!(child.std_closed(1));
        assert_eq!(child.open("/tmp/a.txt", 0).unwrap(), 1);
    }

    #[test]
    fn fill_runs_after_actions_and_cloexec() {
        let mut parent = GuestFdTable::new();
        parent.add_file("/tmp/a.txt", b"alpha");
        // An action opens fd 1, a later action closes it: the
        // setgid fill still covers it.
        let actions = vec![
            SpawnAction7::Open {
                fd: 1,
                path: "/tmp/a.txt".to_string(),
                flags: 0,
            },
            SpawnAction7::Close { fd: 1 },
        ];
        let outcome =
            plan_spawn7(&parent, &[], 100, 0, 204, &actions, &attrs(SETGID_IMAGE)).unwrap();
        assert_eq!(outcome.filled_std_fds, vec![0, 1, 2]);

        // CLOEXEC_DEFAULT drops inherited std slots; a setuid
        // image gets them back as /dev/null, a regular image
        // does not.
        let mut cloexec = attrs(SETUID_IMAGE);
        cloexec.flags = crate::round7::POSIX_SPAWN_CLOEXEC_DEFAULT7;
        let outcome = plan_spawn7(&parent, &[], 100, 0, 205, &[], &cloexec).unwrap();
        assert_eq!(outcome.filled_std_fds, vec![0, 1, 2]);
        let mut cloexec = attrs(REGULAR_IMAGE);
        cloexec.flags = crate::round7::POSIX_SPAWN_CLOEXEC_DEFAULT7;
        let outcome = plan_spawn7(&parent, &[], 100, 0, 206, &[], &cloexec).unwrap();
        assert!(outcome.filled_std_fds.is_empty());
        assert!(outcome.fds.is_empty());
    }

    #[test]
    fn mode_bits_gate_the_fill() {
        assert!(image_is_set_id(S_ISUID));
        assert!(image_is_set_id(S_ISGID));
        assert!(!image_is_set_id(0o100755));
        assert!(!image_is_set_id(0o101777));
        assert_eq!(std_fds_to_fill(SETUID_IMAGE, &[0, 2, 7]), vec![1]);
        assert_eq!(std_fds_to_fill(REGULAR_IMAGE, &[]), Vec::<i32>::new());
        assert_eq!(closed_std_fds(&[1]), vec![0, 2]);
    }
}
