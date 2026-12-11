//! Sums of caller decimals: exact, and the same in every order. The oracle adds digit by digit,
//! as on paper, and shares nothing with the crate.

use std::cmp::Ordering;

use eeg::rust_decimal::Decimal;
use eeg::{Classification, Date, Error, Price, QuarterHour, Regime, Status};
use proptest::prelude::*;
use rust_decimal_macros::dec;

const MAX: Decimal = Decimal::MAX;
const MIN: Decimal = Decimal::MIN;
/// 10⁻²⁸, the finest step of a decimal.
const TINY: Decimal = dec!(0.0000000000000000000000000001);

fn d(y: i32, m: u8, day: u8) -> Date {
    Date::ymd(y, m, day).unwrap()
}

/// The sum as signed decimal digits, least significant (10⁻²⁸) first, carried: all digits are
/// 0 – 9 except the last, which holds the sign.
fn digits(terms: &[Decimal]) -> Vec<i64> {
    let mut sum = vec![0i64; 70];
    for x in terms {
        let text = format!("{}{}", x.mantissa().abs(), "0".repeat(28 - x.scale() as usize));
        let sign = if x.is_sign_negative() { -1 } else { 1 };
        for (place, digit) in sum.iter_mut().zip(text.bytes().rev()) {
            *place += sign * i64::from(digit - b'0');
        }
    }
    let mut carry = 0;
    for place in sum.iter_mut() {
        let v = *place + carry;
        (*place, carry) = (v.rem_euclid(10), v.div_euclid(10));
    }
    sum.push(carry);
    sum
}

fn sign(terms: &[Decimal]) -> Ordering {
    let digits = digits(terms);
    match digits.last() {
        Some(-1) => Ordering::Less,
        _ if digits.iter().all(|x| *x == 0) => Ordering::Equal,
        _ => Ordering::Greater,
    }
}

fn permutations(v: [Decimal; 4]) -> Vec<[Decimal; 4]> {
    let mut out = Vec::new();
    for a in 0..4 {
        for b in (0..4).filter(|b| *b != a) {
            for c in (0..4).filter(|c| *c != a && *c != b) {
                out.push([v[a], v[b], v[c], v[6 - a - b - c]]);
            }
        }
    }
    out
}

fn series(start: QuarterHour, ct: &[Decimal]) -> Vec<(QuarterHour, Price)> {
    ct.iter().enumerate().map(|(i, p)| (start + i as i64, Price::ct_per_kwh(*p))).collect()
}

/// One hour between two positive ones on 1 January 2027, when a single negative hour is zeroed.
fn one_hour_rule(hour: [Decimal; 4]) -> Status {
    let start = QuarterHour::start_of(d(2027, 1, 1));
    let mut ct = [Decimal::ONE; 12];
    ct[4..8].copy_from_slice(&hour);
    let prices = series(start, &ct);
    let rule = Regime::YearlyHours.rule_without_exemptions();
    rule.apply(&prices).unwrap().status(start + 4).unwrap()
}

/// § 51b before the quarter-hour auction: the hour at or below 2 ct/kWh.
fn two_cent_rule(hour: [Decimal; 4]) -> Status {
    let start = QuarterHour::start_of(d(2025, 6, 1));
    let prices = series(start, &hour);
    Regime::TwoCents.rule_without_exemptions().apply(&prices).unwrap().status(start).unwrap()
}

fn expected(zeroed: bool) -> Status {
    if zeroed { Status::Zeroed } else { Status::Paid }
}

fn check(hour: [Decimal; 4]) {
    assert_eq!(one_hour_rule(hour), expected(sign(&hour) == Ordering::Less), "{hour:?}");
    let mut above = hour.to_vec();
    above.extend([dec!(-2); 4]);
    assert_eq!(two_cent_rule(hour), expected(sign(&above) != Ordering::Greater), "{hour:?} at 2 ct");
}

#[test]
fn the_order_of_the_prices_does_not_matter() {
    for hour in permutations([MAX, -TINY, MIN, Decimal::ZERO]) {
        assert_eq!(one_hour_rule(hour), Status::Zeroed, "{hour:?}");
    }
    for hour in permutations([TINY, dec!(10), dec!(-10), -TINY]) {
        assert_eq!(one_hour_rule(hour), Status::Paid, "{hour:?}");
    }
    for hour in permutations([dec!(8), TINY, Decimal::ZERO, Decimal::ZERO]) {
        assert_eq!(two_cent_rule(hour), Status::Paid, "{hour:?}");
    }
    for hour in permutations([dec!(8), -TINY, Decimal::ZERO, Decimal::ZERO]) {
        assert_eq!(two_cent_rule(hour), Status::Zeroed, "{hour:?}");
    }
}

/// Every ordered choice of four from the bounds, the finest steps, and scales in between.
#[test]
fn every_mix_of_extreme_prices() {
    let pool =
        [MAX, MIN, MAX - Decimal::ONE, TINY, -TINY, dec!(0.5), dec!(-10), dec!(10), dec!(8), Decimal::ZERO];
    for a in pool {
        for b in pool {
            for c in pool {
                for e in pool {
                    check([a, b, c, e]);
                }
            }
        }
    }
}

fn zeroed_hours(prices: &[(QuarterHour, Price)]) -> Classification<'_> {
    Regime::EveryQuarterHour.rule_without_exemptions().apply(prices).unwrap()
}

/// `sum_over` of these quantities, one per zeroed quarter hour.
fn total(quantities: &[Decimal]) -> Result<Decimal, Error> {
    let start = QuarterHour::start_of(d(2026, 5, 1));
    let prices = series(start, &vec![dec!(-1); quantities.len()]);
    zeroed_hours(&prices).sum_over(quantities.iter().enumerate().map(|(i, x)| (start + i as i64, *x)))
}

#[test]
fn the_order_of_the_quantities_does_not_matter() {
    for q in permutations([MAX, Decimal::ONE, MIN, Decimal::ZERO]) {
        assert_eq!(total(&q), Ok(Decimal::ONE), "{q:?}");
    }
    for q in permutations([MAX, -TINY, MIN, Decimal::ZERO]) {
        assert_eq!(total(&q), Ok(-TINY), "{q:?}");
    }
    for q in permutations([MAX, MAX, MIN, Decimal::ONE]) {
        assert_eq!(total(&q), Err(Error::Overflow), "{q:?}");
    }
    assert_eq!(total(&[]), Ok(Decimal::ZERO));
}

#[test]
fn a_total_keeps_its_places_and_rounds_once() {
    assert_eq!(total(&[dec!(1.50), dec!(1.5)]).unwrap().to_string(), "3.00");
    assert_eq!(total(&[dec!(0.25), dec!(-1)]).unwrap().to_string(), "-0.75");
    // 29 digits are one too many: rounded once, half away from zero.
    let half = dec!(0.0000000000000000000000000005);
    assert_eq!(total(&[dec!(10), half]), Ok(dec!(10.000000000000000000000000001)));
    assert_eq!(total(&[dec!(-10), -half]), Ok(dec!(-10.000000000000000000000000001)));
    assert_eq!(total(&[MAX, dec!(0.4)]), Ok(MAX));
    assert_eq!(total(&[MAX, dec!(0.5)]), Err(Error::Overflow));
}

/// Any decimal, half of them of one size so that they cancel.
fn decimal() -> impl Strategy<Value = Decimal> {
    prop_oneof![
        (any::<i128>(), 0u32..=28).prop_map(|(m, scale)| Decimal::from_i128_with_scale(m >> 32, scale)),
        (-30i64..30, 0u32..=28).prop_map(|(m, scale)| Decimal::new(m, scale)),
        (-30i64..30).prop_map(Decimal::from),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn an_hour_compares_like_the_paper_sum(a in decimal(), b in decimal(), c in decimal(), cancel in 0..3) {
        let last = match cancel { 0 => -a, 1 => -b, _ => c };
        for hour in permutations([a, b, c, last]) {
            check(hour);
        }
    }

    #[test]
    fn a_total_equals_the_paper_sum(mut q in prop::collection::vec(decimal(), 0..20), cancel in any::<bool>()) {
        if cancel {
            q.extend(q.clone().iter().skip(1).map(|x| -*x));
        }
        let sum = total(&q);
        let mut other = q.clone();
        other.reverse();
        prop_assert_eq!(total(&other), sum);
        other.sort();
        prop_assert_eq!(total(&other), sum);
        if let Ok(sum) = sum {
            // Off by at most half a unit in the last place the total has.
            q.push(-sum);
            let rest = digits(&q);
            let place = 28 - sum.scale() as usize;
            let exact = rest.iter().all(|x| *x == 0);
            let top = if rest.last() == Some(&-1) { 9 } else { 0 };
            prop_assert!(exact || rest[place..rest.len() - 1].iter().all(|x| *x == top), "{:?}", rest);
            // It rounds only when its digits are used up.
            prop_assert!(exact || sum.mantissa().abs() > Decimal::MAX.mantissa() / 10 - 1, "{}", sum);
        }
    }
}
