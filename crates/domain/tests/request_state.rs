use oblivaroo_domain::RequestState::*;

#[test]
fn drafted_to_verified_is_rejected() {
    let err = Drafted.transition(Verified).unwrap_err();
    assert_eq!((err.from, err.to), (Drafted, Verified));
}

#[test]
fn approved_must_precede_sent() {
    assert!(Drafted.transition(Sent).is_err());
    assert_eq!(Drafted.transition(Approved).unwrap(), Approved);
    assert_eq!(Approved.transition(Sent).unwrap(), Sent);
}

#[test]
fn full_happy_path_is_valid() {
    let mut s = Drafted;
    for next in [
        Approved,
        Sent,
        Received,
        Answered,
        DeclaredDeleted,
        Verified,
    ] {
        s = s.transition(next).unwrap();
    }
    assert_eq!(s, Verified);
}

#[test]
fn terminal_states_have_no_exit() {
    for t in [Verified, Rejected, Expired] {
        for to in [
            Drafted,
            Approved,
            Sent,
            Received,
            Answered,
            DeclaredDeleted,
            Verified,
        ] {
            assert!(t.transition(to).is_err(), "{t:?} -> {to:?}");
        }
    }
}
