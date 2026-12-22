//! Income per tick, and how a full store reduces it.

use crate::{Amount, TICKS_PER_SECOND};

/// Income per tick of one building or the core. `boost` is in percent.
pub fn per_tick(per_second: Amount, level: u16, boost: u32) -> Amount {
    // The data only allows rates that divide evenly into ticks.
    let base = i128::from(per_second.micros() / TICKS_PER_SECOND);
    clamp(base * i128::from(level) * i128::from(100 + boost) / 100)
}

/// What is left of `income` at this stock: all of it up to the cap, then
/// `((3 × cap - stock) / (2 × cap))²` of it, and nothing from 3× cap.
pub fn soft_cap(income: Amount, stock: Amount, cap: Amount) -> Amount {
    if stock <= cap {
        return income;
    }
    let cap = i128::from(cap.micros());
    let room = 3 * cap - i128::from(stock.micros());
    if room <= 0 {
        return Amount::ZERO;
    }
    // Two steps, because squaring first could overflow. Each rounds to the
    // nearest, since always rounding down would add up over many ticks.
    let scale = |micros: i128| (micros * room + cap) / (2 * cap);
    clamp(scale(scale(i128::from(income.micros()))))
}

/// For display.
pub fn per_second(per_tick: Amount) -> Amount {
    clamp(i128::from(per_tick.micros()) * i128::from(TICKS_PER_SECOND))
}

fn clamp(micros: i128) -> Amount {
    i64::try_from(micros)
        .ok()
        .and_then(Amount::from_micros)
        .unwrap_or(Amount::MAX)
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
    fn largest_amounts_do_not_overflow() {
        let max = Amount::MAX;
        assert_eq!(soft_cap(max, max, max), max);
        let half = Amount::from_micros(max.micros() / 2).unwrap();
        assert_eq!(soft_cap(max, max, half).micros(), max.micros() / 4);
        assert_eq!(per_tick(max, u16::MAX, u32::from(u16::MAX)), max);
    }

    #[test]
    fn per_tick_by_hand() {
        assert_eq!(per_tick(units("1"), 1, 0).micros(), 100_000);
        assert_eq!(per_tick(units("0.7"), 3, 0).micros(), 210_000);
        assert_eq!(per_tick(units("0.7"), 3, 50).micros(), 315_000);
    }
}
