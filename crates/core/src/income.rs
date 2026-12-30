//! Income per tick, and how a full store reduces it.

use crate::{Amount, TICKS_PER_SECOND};

/// The soft cap works in millionths of the full income.
const FULL: i64 = 1_000_000;

/// Income per tick of one building or the core. `boost` is in percent.
pub fn per_tick(per_second: Amount, level: u16, boost: u32) -> Amount {
    // The data only allows rates that divide evenly into ticks.
    let base = per_second.micros() / TICKS_PER_SECOND;
    let percent = i64::from(level) * (100 + i64::from(boost));
    clamp(base.saturating_mul(percent) / 100)
}

/// What is left of `income` at this stock: all of it up to the cap, then
/// `((3 × cap - stock) / (2 × cap))²` of it, and nothing from 3× cap.
///
/// `cap` must be a whole number of units, at least 1. Above 9 million units per tick, income
/// stops growing instead of overflowing.
pub fn soft_cap(income: Amount, stock: Amount, cap: Amount) -> Amount {
    if stock <= cap {
        return income;
    }
    let room = 3 * cap.micros() - stock.micros();
    if room <= 0 {
        return Amount::ZERO;
    }
    // Dividing the cap first keeps every step within 64 bits.
    let step = 2 * cap.micros() / FULL;
    let share = ((room + step / 2) / step).min(FULL);
    let scale = |micros: i64| micros.saturating_mul(share).saturating_add(FULL / 2) / FULL;
    clamp(scale(scale(income.micros())))
}

/// The stock after this many ticks, or as soon as it reaches `goal`, and how
/// many ticks that took. Exactly what adding [`soft_cap`] in each tick gives,
/// but in one step up to the cap. For tools that play thousands of runs.
#[cfg(feature = "dev")]
pub fn stock_after(
    income: Amount,
    mut stock: Amount,
    cap: Amount,
    ticks: u64,
    goal: Option<Amount>,
) -> (u64, Amount) {
    let mut passed = 0;
    while passed < ticks && goal.is_none_or(|goal| stock < goal) {
        let now = soft_cap(income, stock, cap);
        if now == Amount::ZERO {
            return (ticks, stock);
        }
        let steps = if stock <= cap {
            let left = cap.micros() - stock.micros();
            let full = left / now.micros() + 1;
            let missing = goal.map(|goal| goal.micros() - stock.micros());
            let needed = missing.map(|missing| (missing + now.micros() - 1) / now.micros());
            let steps = needed.map_or(full, |needed| needed.min(full));
            u64::try_from(steps).unwrap_or(1).min(ticks - passed)
        } else {
            1
        };
        let more = i64::try_from(steps).unwrap_or(i64::MAX);
        stock = clamp(stock.micros() + now.micros().saturating_mul(more));
        passed += steps;
    }
    (passed, stock)
}

/// The stock from which [`soft_cap`] leaves nothing.
pub fn income_stops_at(cap: Amount) -> Amount {
    clamp(cap.micros().saturating_mul(3))
}

/// `cap × factor`, where `cap` is a whole number of units.
#[cfg(feature = "dev")]
pub fn times(cap: Amount, factor: Amount) -> Amount {
    let units = cap.micros() / Amount::UNIT;
    clamp(units.saturating_mul(factor.micros()))
}

pub fn percent_of(amount: Amount, percent: u32) -> Amount {
    // By far the most common, and dividing is slow.
    if percent == 100 || amount == Amount::ZERO {
        return amount;
    }
    // Dividing first, so that the largest amounts fit within 64 bits too.
    let (whole, rest) = (amount.micros() / 100, amount.micros() % 100);
    let percent = i64::from(percent);
    clamp(
        whole
            .saturating_mul(percent)
            .saturating_add(rest * percent / 100),
    )
}

/// For display.
pub fn per_second(per_tick: Amount) -> Amount {
    clamp(per_tick.micros().saturating_mul(TICKS_PER_SECOND))
}

fn clamp(micros: i64) -> Amount {
    Amount::from_micros(micros).unwrap_or(Amount::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(text: &str) -> Amount {
        Amount::parse(text).unwrap()
    }

    #[test]
    fn soft_cap_by_hand() {
        let last_micro = Amount::from_micros(299_999_999).unwrap();
        for (stock, expected) in [
            (units("0"), 1_000_000),
            (units("99.999999"), 1_000_000),
            (units("100"), 1_000_000),
            // (199.99 / 200)² and (199.999999 / 200)²
            (units("100.01"), 999_900),
            (units("100.000001"), 1_000_000),
            (units("150"), 562_500),
            (units("200"), 250_000),
            (units("250"), 62_500),
            (units("299"), 25),
            (last_micro, 0),
            (units("300"), 0),
            (units("5000"), 0),
        ] {
            let income = soft_cap(units("1"), stock, units("100"));
            assert_eq!(income.micros(), expected, "at {stock:?}");
        }
    }

    #[test]
    fn income_never_rises_with_stock() {
        let mut last = Amount::MAX;
        for step in 0..=3500 {
            let stock = Amount::from_micros(step * 100_003).unwrap();
            let income = soft_cap(units("0.7"), stock, units("100"));
            assert!(income <= last);
            last = income;
        }
    }

    #[test]
    fn stays_close_to_the_exact_curve() {
        for cap in ["100", "464", "708", "123456", "1000000"] {
            let cap = units(cap);
            for step in 101..300 {
                let stock = Amount::from_micros(cap.micros() / 100 * step).unwrap();
                let income = soft_cap(units("1000"), stock, cap).micros();
                let room = i128::from(3 * cap.micros() - stock.micros());
                let whole = i128::from(2 * cap.micros());
                let exact = 1_000_000_000 * room * room / (whole * whole);
                let error = (i128::from(income) - exact).abs();
                assert!(
                    error <= exact / 100_000 + 2000,
                    "{cap:?} {stock:?}: {error}"
                );
            }
        }
    }

    #[test]
    fn largest_amounts_do_not_overflow() {
        let max = Amount::MAX;
        assert_eq!(soft_cap(max, max, max), max);
        let half = Amount::from_micros(max.micros() / 2).unwrap();
        assert!(soft_cap(max, max, half) >= units("1000000"));
        assert!(per_tick(max, u16::MAX, u32::from(u16::MAX)) > units("1000000000"));
        assert_eq!(per_second(max), max);
        assert_eq!(percent_of(max, 100), max);
        assert_eq!(percent_of(max, 50), half);
        assert_eq!(percent_of(max, u32::MAX), max);
    }

    #[cfg(feature = "dev")]
    #[test]
    fn jumping_ahead_is_the_same_as_every_tick() {
        for (income, from, cap) in [
            ("0", "5", "100"),
            ("0.7", "0", "100"),
            ("0.7", "100", "100"),
            ("33.333333", "0.5", "100"),
            ("4", "180", "100"),
            ("4", "300", "100"),
            ("500", "0", "100"),
        ] {
            let (income, from, cap) = (units(income), units(from), units(cap));
            for goal in [None, Some(units("99.9")), Some(units("100")), Some(cap)] {
                for ticks in [0, 1, 2, 140, 143, 1000] {
                    let (mut stock, mut passed) = (from, 0);
                    while passed < ticks && goal.is_none_or(|goal| stock < goal) {
                        stock = stock.saturating_add(soft_cap(income, stock, cap));
                        passed += 1;
                    }
                    let found = stock_after(income, from, cap, ticks, goal);
                    assert_eq!(found.1, stock, "{income:?} {from:?} {goal:?} {ticks}");
                    assert_eq!(found.0, passed, "{income:?} {from:?} {goal:?} {ticks}");
                }
            }
        }
    }

    #[test]
    fn percent_of_rounds_down() {
        for (micros, percent, expected) in [(199, 50, 99), (99, 101, 99), (250, 115, 287)] {
            let amount = Amount::from_micros(micros).unwrap();
            assert_eq!(percent_of(amount, percent).micros(), expected);
        }
    }

    #[test]
    fn per_tick_by_hand() {
        assert_eq!(per_tick(units("1"), 1, 0).micros(), 100_000);
        assert_eq!(per_tick(units("0.7"), 3, 0).micros(), 210_000);
        assert_eq!(per_tick(units("0.7"), 3, 50).micros(), 315_000);
    }
}
