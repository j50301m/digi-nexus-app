use std::iter::Sum;

/// A card statistic may be absent. Absence propagates through arithmetic and never
/// participates in a comparison (§2-5-3, §2-9-2, Q2807, Q6025).
/// Arithmetic saturates at the underlying integer limits, like engine modifier arithmetic.
#[derive(Clone, Copy, Debug)]
pub struct CardNumber<T>(Option<T>);

impl<T> CardNumber<T> {
    pub const ABSENT: Self = Self(None);

    pub const fn new(value: T) -> Self {
        Self(Some(value))
    }

    #[cfg(test)]
    pub fn test_value(self) -> T {
        self.0.expect("fixture statistic must exist")
    }

    pub fn matches(self, predicate: impl FnOnce(Self) -> bool) -> bool {
        self.0.is_some() && predicate(self)
    }

    pub fn absent_or(self, predicate: impl FnOnce(Self) -> bool) -> bool {
        self.0.is_none() || predicate(self)
    }

    pub fn exists(&self) -> bool {
        self.0.is_some()
    }

    pub(in crate::internals) const fn from_option(value: Option<T>) -> Self {
        Self(value)
    }

    pub(in crate::internals) fn raw(self) -> Option<T> {
        self.0
    }
}

impl<T: PartialEq> PartialEq for CardNumber<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0
            .as_ref()
            .zip(other.0.as_ref())
            .is_some_and(|(a, b)| a == b)
    }
}

impl<T: PartialEq> PartialEq<T> for CardNumber<T> {
    fn eq(&self, other: &T) -> bool {
        self.0.as_ref().is_some_and(|a| a == other)
    }
}

impl<T: PartialOrd> PartialOrd for CardNumber<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.0.as_ref()?.partial_cmp(other.0.as_ref()?)
    }
}

impl<T: PartialOrd> PartialOrd<T> for CardNumber<T> {
    fn partial_cmp(&self, other: &T) -> Option<std::cmp::Ordering> {
        self.0.as_ref()?.partial_cmp(other)
    }
}

impl<T: PartialOrd> CardNumber<T> {
    pub fn equal_to(self, other: impl Into<Self>) -> bool {
        self.0.zip(other.into().0).is_some_and(|(a, b)| a == b)
    }

    pub fn at_most(self, other: impl Into<Self>) -> bool {
        self.0.zip(other.into().0).is_some_and(|(a, b)| a <= b)
    }

    pub fn at_least(self, other: impl Into<Self>) -> bool {
        self.0.zip(other.into().0).is_some_and(|(a, b)| a >= b)
    }
}

impl<T: Ord> CardNumber<T> {
    /// Missing members are ineligible for an extremum, including an all-missing pool.
    pub fn lowest(values: impl IntoIterator<Item = Self>) -> Self {
        Self(values.into_iter().filter_map(|value| value.0).min())
    }

    pub fn highest(values: impl IntoIterator<Item = Self>) -> Self {
        Self(values.into_iter().filter_map(|value| value.0).max())
    }
}

impl<T> From<T> for CardNumber<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

macro_rules! arithmetic {
    ($ty:ty) => {
        /// Every selected addend must have a value. The empty selection totals zero.
        impl Sum for CardNumber<$ty> {
            fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                iter.fold(Self::new(0), Self::plus)
            }
        }

        impl CardNumber<$ty> {
            pub fn plus(self, other: impl Into<Self>) -> Self {
                Self(self.0.zip(other.into().0).map(|(a, b)| a.saturating_add(b)))
            }

            pub fn minus(self, other: impl Into<Self>) -> Self {
                Self(self.0.zip(other.into().0).map(|(a, b)| a.saturating_sub(b)))
            }

            pub fn times(self, factor: $ty) -> Self {
                Self(self.0.map(|value| value.saturating_mul(factor)))
            }

            pub fn divided_by(self, divisor: std::num::NonZero<$ty>) -> Self {
                Self(self.0.map(|value| value.saturating_div(divisor.get())))
            }

            pub fn capped(self, maximum: $ty) -> Self {
                Self(self.0.map(|value| value.min(maximum)))
            }

            pub fn floored(self, minimum: $ty) -> Self {
                Self(self.0.map(|value| value.max(minimum)))
            }
        }
    };
}
arithmetic!(u8);
arithmetic!(i32);

impl CardNumber<u8> {
    pub fn widened(self) -> CardNumber<i32> {
        CardNumber(self.0.map(i32::from))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_saturates_without_turning_overflow_into_absence() {
        let high = CardNumber::new(i32::MAX);
        let low = CardNumber::new(i32::MIN);
        assert!(high.plus(1).equal_to(i32::MAX));
        assert!(low.minus(1).equal_to(i32::MIN));
        assert!(high.times(2).equal_to(i32::MAX));
        assert!(
            low.divided_by(std::num::NonZero::new(-1).unwrap())
                .equal_to(i32::MAX)
        );
        assert!(
            [high, high]
                .into_iter()
                .sum::<CardNumber<_>>()
                .equal_to(i32::MAX)
        );
        assert!(CardNumber::new(u8::MAX).plus(1).equal_to(u8::MAX));
        assert!(CardNumber::new(0u8).minus(1).equal_to(0));
        assert!(
            ![high, CardNumber::ABSENT]
                .into_iter()
                .sum::<CardNumber<_>>()
                .exists()
        );
    }

    #[test]
    fn a_missing_bound_is_not_an_unconstrained_filter_or_an_operation() {
        use crate::{CardDef, CardFilter};
        let zero = CardDef {
            level: CardNumber::new(3),
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        assert!(CardFilter::any().matches(Some(crate::LiveCard::loose(&zero))));
        assert!(
            CardFilter::any()
                .max_play_cost(0)
                .matches(Some(crate::LiveCard::loose(&zero)))
        );
        assert!(
            !CardFilter::any()
                .max_play_cost(CardNumber::<i32>::ABSENT)
                .matches(Some(crate::LiveCard::loose(&zero)))
        );
        assert!(
            !CardFilter::any()
                .max_level(CardNumber::<u8>::ABSENT)
                .matches(Some(crate::LiveCard::loose(&zero)))
        );
        assert!(
            !CardFilter::any()
                .max_play_cost(0)
                .matches(Some(crate::LiveCard::loose(&CardDef::EMPTY)))
        );
        assert!(matches!(
            crate::Outcome::reduce_play_cost_amount(CardNumber::ABSENT),
            crate::Outcome::Nothing
        ));
        assert!(matches!(
            crate::Outcome::modify_dp_amount(1, CardNumber::ABSENT, crate::DurationData::ThisTurn),
            crate::Outcome::Nothing
        ));
        assert!(matches!(
            crate::Outcome::trash_top_deck_amount(0, CardNumber::ABSENT),
            crate::Outcome::Nothing
        ));
    }

    #[test]
    fn absence_stays_outside_comparisons_arithmetic_and_selected_totals() {
        let none = CardNumber::<i32>::ABSENT;
        let zero = CardNumber::new(0);
        assert!(!none.equal_to(none));
        assert!(!none.at_most(zero));
        assert!(!none.at_least(zero));
        assert!(zero.equal_to(0));
        assert!(!none.times(0).plus(1).floored(0).exists());
        assert!(!CardNumber::lowest([none, none]).exists());
        assert!(CardNumber::lowest([none, zero]).equal_to(0));
        assert!(CardNumber::highest([none, CardNumber::new(5)]).equal_to(5));
        assert!(![zero, none].into_iter().sum::<CardNumber<_>>().exists());
        assert!(
            std::iter::empty::<CardNumber<i32>>()
                .sum::<CardNumber<_>>()
                .equal_to(0)
        );
        assert!(
            [CardNumber::new(2), CardNumber::new(3)]
                .into_iter()
                .sum::<CardNumber<_>>()
                .equal_to(5)
        );
        assert!(!CardNumber::<u8>::ABSENT.widened().exists());
    }
}
