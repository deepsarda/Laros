//! Unit tests for `InhabitedFn` DNF-antichain algebra and widening guards.

use laros_types::InhabitedFn;

#[test]
fn inhabited_fn_subsumption_and_distributive_and_over_or() {
    let a = InhabitedFn::param(0);
    let b = InhabitedFn::param(1);
    let c = InhabitedFn::param(2);

    // Subsumption: A | (A & B) == A.
    let a_and_b = a.and(&b);
    assert_eq!(a_and_b.masks(), &[0b11]);
    let subsumed = a.or(&a_and_b);
    assert_eq!(subsumed.masks(), &[0b01]);

    // Distributive AND over OR: (A | B) & (A | C) == A | (B & C) == [0b001, 0b110].
    let a_or_b = a.or(&b);
    let a_or_c = a.or(&c);
    let dist = a_or_b.and(&a_or_c);
    assert_eq!(dist.masks(), &[0b001, 0b110]);

    // Evaluation of `A | (B & C)`:
    assert_eq!(
        dist.eval(&[
            InhabitedFn::FALSE,
            InhabitedFn::always_true(),
            InhabitedFn::always_true()
        ]),
        InhabitedFn::always_true()
    );
    assert_eq!(
        dist.eval(&[
            InhabitedFn::FALSE,
            InhabitedFn::always_true(),
            InhabitedFn::FALSE
        ]),
        InhabitedFn::FALSE
    );
    assert_eq!(
        dist.eval(&[
            InhabitedFn::always_true(),
            InhabitedFn::FALSE,
            InhabitedFn::FALSE
        ]),
        InhabitedFn::always_true()
    );
}

#[test]
fn inhabited_fn_normalize_widens_to_true_beyond_64_incomparable_masks() {
    // 4-element subsets of an 8-element set: C(8, 4) = 70 > 64 mutually incomparable bitmasks.
    let mut f = InhabitedFn::FALSE;
    let mut count = 0usize;
    for mask in 0u32..(1u32 << 8) {
        if mask.count_ones() == 4 {
            let mut term = InhabitedFn::always_true();
            for bit in 0..8u32 {
                if (mask & (1 << bit)) != 0 {
                    term = term.and(&InhabitedFn::param(bit));
                }
            }
            f = f.or(&term);
            count += 1;
            if count <= 64 {
                assert_eq!(
                    f.masks().len(),
                    count,
                    "up to 64 incomparable masks must remain exact"
                );
            }
        }
    }
    assert_eq!(count, 70);
    assert!(
        f.is_always_true(),
        "antichain exceeding 64 masks must conservatively widen to TRUE, got {:?}",
        f.masks()
    );
}

#[test]
fn inhabited_fn_and_widens_to_true_when_product_exceeds_512_pairs() {
    // Build two antichains of 25 incomparable masks each (25 * 25 = 625 > 512):
    // lhs uses 3-subsets of bits 0..7 (C(7,3)=35 >= 25), rhs uses 3-subsets of bits 7..14.
    let build_antichain = |offset: u32, limit: usize| -> InhabitedFn {
        let mut acc = InhabitedFn::FALSE;
        let mut added = 0usize;
        for m in 0u32..(1u32 << 7) {
            if m.count_ones() == 3 {
                let mut term = InhabitedFn::always_true();
                for bit in 0..7u32 {
                    if (m & (1 << bit)) != 0 {
                        term = term.and(&InhabitedFn::param(offset + bit));
                    }
                }
                acc = acc.or(&term);
                added += 1;
                if added == limit {
                    break;
                }
            }
        }
        assert_eq!(acc.masks().len(), limit);
        acc
    };

    let lhs = build_antichain(0, 25);
    let rhs = build_antichain(7, 25);
    let prod = lhs.and(&rhs);
    assert!(
        prod.is_always_true(),
        "and() with 25*25 = 625 > 512 pairs must conservatively widen to TRUE"
    );
}
