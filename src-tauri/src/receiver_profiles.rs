//! Profile notifications are independent of USB analog telemetry.
//! Only the M1 V5 TMR (4212) with this receiver has been verified.
pub fn is_receiver(vid: u16, pid: u16) -> bool {
    (vid, pid) == (0x3151, 0x5038)
}

pub fn profile_input<T>(
    dev_id: u32,
    legacy: bool,
    receivers: usize,
    mut inputs: impl Iterator<Item = T>,
) -> Option<T> {
    // Config and notification collections have different MI numbers. Do
    // not associate them by VID/PID when another receiver is present.
    if dev_id != 4212 || legacy || receivers != 1 {
        return None;
    }
    let input = inputs.next()?;
    inputs.next().is_none().then_some(input)
}

pub fn is_profile_notice(report: &[u8]) -> bool {
    matches!(report, [5, 1, 0..=3, ..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_single_verified_receiver_and_input_are_eligible() {
        assert!(is_receiver(0x3151, 0x5038));
        assert!(!is_receiver(0x3151, 0x5037));
        assert!(!is_receiver(0x38ee, 0x5038));
        let input = |id, legacy, devices, count| profile_input(id, legacy, devices, 0..count);
        assert_eq!(input(4212, false, 1, 1), Some(0));
        for id in [0, 2704, 3429, 4211] {
            assert_eq!(input(id, false, 1, 1), None);
        }
        assert_eq!(input(4212, true, 1, 1), None);
        for (devices, reports) in [(0, 1), (2, 1), (1, 2), (1, 0)] {
            assert_eq!(input(4212, false, devices, reports), None);
        }
    }

    #[test]
    fn only_profile_changes_pass_the_receiver_filter() {
        for p in 0..=3 {
            assert!(is_profile_notice(&[5, 1, p, 0]));
        }
        for data in [&[5, 1][..], &[5, 1, 4], &[4, 1, 1], &[5, 0x1b, 1], &[5, 4, 1]] {
            assert!(!is_profile_notice(data));
        }
    }
}
