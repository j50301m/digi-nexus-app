use super::*;

/// Immutable lookup by printed number, with stable sorted enumeration.
pub struct Registry {
    cards: Vec<&'static CardDef>,
    by_number: std::collections::HashMap<&'static str, &'static CardDef>,
}

impl Registry {
    pub fn new(mut cards: Vec<&'static CardDef>) -> Self {
        cards.sort_by(|a, b| a.number.cmp(b.number));
        let by_number = cards.iter().map(|&card| (card.number, card)).collect();
        Registry { cards, by_number }
    }
    pub fn get(&self, number: &str) -> Option<&'static CardDef> {
        self.by_number.get(number).copied()
    }

    /// Every number this physical print answers to; unknown prints retain their own number.
    pub fn rule_numbers<'a>(&self, number: &'a str) -> impl Iterator<Item = &'a str> {
        std::iter::once(number).chain(
            self.get(number)
                .into_iter()
                .flat_map(|card| card.also_card_numbers.iter().copied()),
        )
    }

    /// Count physical copies once for each of their rule card numbers (§2-3-4-5).
    pub fn rule_number_counts<'a>(
        &self,
        numbers: impl IntoIterator<Item = &'a str>,
    ) -> std::collections::BTreeMap<String, u32> {
        let mut counts = std::collections::BTreeMap::new();
        for number in numbers {
            for rule_number in self
                .rule_numbers(number)
                .collect::<std::collections::BTreeSet<_>>()
            {
                *counts.entry(rule_number.to_owned()).or_default() += 1;
            }
        }
        counts
    }

    pub fn same_card_number(&self, a: &str, b: &str) -> bool {
        self.rule_numbers(a)
            .any(|number| self.rule_numbers(b).any(|other| number == other))
    }

    /// Optional printed values for client presentation; card rules use `CardNumber` queries.
    pub fn display_stats(&self, number: &str) -> Option<crate::PrintedCardStats> {
        let card = self.get(number)?;
        Some(crate::PrintedCardStats {
            dp: card.dp.raw(),
            play_cost: card.play_cost.raw(),
            use_cost: card
                .dual
                .as_ref()
                .map_or(card.play_cost, |dual| dual.use_cost)
                .raw(),
        })
    }

    /// Every registered card, sorted by number — for tooling that needs the whole pool
    /// (the bot-vs-bot soak harness's random deck builder).
    pub fn all(&self) -> &[&'static CardDef] {
        &self.cards
    }
}

/// Card lookup available inside effects; definitions remain owned by the registry.
#[derive(Clone, Copy)]
pub struct CardReader<'a>(&'a Registry);

impl<'a> CardReader<'a> {
    pub fn get(self, number: &str) -> Option<LiveCard<'static>> {
        self.0.get(number).map(LiveCard::loose)
    }
    pub(in crate::internals) fn raw(self) -> &'a Registry {
        self.0
    }
}

pub trait RegistryRead<'a>: Copy {
    fn read_registry(self) -> CardReader<'a>;
}
impl<'a> RegistryRead<'a> for &'a Registry {
    fn read_registry(self) -> CardReader<'a> {
        CardReader(self)
    }
}
impl<'a> RegistryRead<'a> for CardReader<'a> {
    fn read_registry(self) -> CardReader<'a> {
        self
    }
}
impl<'a> RegistryRead<'a> for &CardReader<'a> {
    fn read_registry(self) -> CardReader<'a> {
        *self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card_def::query_read::RawCardFacts;

    #[test]
    fn lookup_preserves_sorted_enumeration_and_registry_identity() {
        static A: CardDef = CardDef {
            number: "A",
            ..CardDef::EMPTY
        };
        static OTHER_A: CardDef = CardDef {
            number: "A",
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static B: CardDef = CardDef {
            number: "B",
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&B, &A]);
        assert_eq!(
            registry
                .all()
                .iter()
                .map(|card| card.number)
                .collect::<Vec<_>>(),
            vec!["A", "B"]
        );
        assert!(std::ptr::eq(registry.get("A").unwrap(), &A));
        assert!(std::ptr::eq(
            Registry::new(vec![&OTHER_A]).get("A").unwrap(),
            &OTHER_A
        ));
        assert!(registry.get("unknown").is_none());
        assert!(Registry::new(vec![]).get("A").is_none());
        let full = crate::card_registry();
        for card in full.all() {
            let before = full
                .cards
                .binary_search_by(|candidate| candidate.number.cmp(card.number))
                .unwrap();
            assert!(std::ptr::eq(
                full.get(card.number).unwrap(),
                full.cards[before]
            ));
        }
    }

    #[test]
    fn rb_rule_numbers_count_together_without_redirecting_prints_or_text_queries() {
        let registry = crate::card_registry();
        for (rb, p) in [
            ("RB1-004", "P-009"),
            ("RB1-006", "P-058"),
            ("RB1-007", "P-010"),
        ] {
            let rb_card = registry.get(rb).unwrap();
            let p_card = registry.get(p).unwrap();
            assert_eq!(rb_card.number, rb);
            assert_eq!(p_card.number, p);
            assert!(rb_card.same_number_as(p_card));
            assert!(p_card.same_number_as(rb_card));
            assert!(!rb_card.same_number_as(registry.get("ST1-03").unwrap()));
            assert!(!rb_card.printed_number_is_any(&[p]));
            let numbers = [rb, rb, p, p, p];
            let counts = registry.rule_number_counts(numbers);
            assert_eq!(counts.get(rb), Some(&2));
            assert_eq!(counts.get(p), Some(&5));
            let mut game = crate::Game::new();
            game.players[0].breeding = vec![crate::Instance::new(1, vec![rb.into()])];
            let live = crate::cards::common::field_top_card_def(
                crate::state::Board::full(&game, 0),
                &registry,
                1,
            )
            .unwrap();
            assert!(live.same_number_as(p_card));
            assert!(
                CardReader(&registry)
                    .get(rb)
                    .unwrap()
                    .same_number_as(p_card)
            );
        }
    }

    #[test]
    fn number_overlap_does_not_invent_transitive_aliases() {
        static A: CardDef = CardDef {
            number: "A",
            also_card_numbers: &["B"],
            ..CardDef::EMPTY
        };
        static B: CardDef = CardDef {
            number: "B",
            also_card_numbers: &["C"],
            ..CardDef::EMPTY
        };
        static C: CardDef = CardDef {
            number: "C",
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&A, &B, &C]);
        assert!(registry.same_card_number("A", "B"));
        assert!(registry.same_card_number("B", "C"));
        assert!(!registry.same_card_number("A", "C"));
        assert!(registry.same_card_number("unknown", "unknown"));
    }
}
