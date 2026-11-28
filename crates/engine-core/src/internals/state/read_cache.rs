use super::*;

type PersistentSource = (EffectSet, ActiveAt, Iid, Pid, EffectOrigin);

type CachedRead = (
    Iid,
    ReadDepth,
    ReadInformation,
    Result<Vec<MemoEntry>, EngineFault>,
);

/// One immutable board query; the borrowed registry cannot be replaced during its lifetime.
pub(in crate::internals) struct ReadCache<'a> {
    game: &'a Game,
    registry: &'a Registry,
    entries: RefCell<Vec<CachedRead>>,
    sources: std::cell::OnceCell<Vec<PersistentSource>>,
}

impl<'a> ReadCache<'a> {
    pub(in crate::internals) fn new(game: &'a Game, registry: &'a Registry) -> Self {
        Self {
            game,
            registry,
            entries: RefCell::new(Vec::new()),
            sources: std::cell::OnceCell::new(),
        }
    }

    pub(super) fn visit_sources(
        &self,
        game: &Game,
        registry: &Registry,
        mut visit: impl FnMut(EffectSet, ActiveAt, Iid, Pid, EffectOrigin),
    ) {
        if !std::ptr::eq(self.game, game) || !std::ptr::eq(self.registry, registry) {
            return for_each_persistent_source(game, registry, visit);
        }
        let sources = self.sources.get_or_init(|| {
            let mut sources = Vec::new();
            for_each_persistent_source(game, registry, |set, loc, iid, owner, origin| {
                sources.push((set, loc, iid, owner, origin));
            });
            sources
        });
        for (set, loc, iid, owner, origin) in sources {
            visit(*set, *loc, *iid, *owner, origin.clone());
        }
    }

    pub(super) fn settled(
        &self,
        game: &Game,
        registry: &Registry,
        iid: Iid,
        budget: ReadBudget<'_>,
    ) -> Result<Vec<MemoEntry>, EngineFault> {
        if !std::ptr::eq(self.game, game) || !std::ptr::eq(self.registry, registry) {
            return settled_modifiers(game, registry, iid, budget);
        }
        if let Ok(entries) = self.entries.try_borrow()
            && let Some((_, _, _, value)) =
                entries.iter().find(|(entity, depth, information, _)| {
                    *entity == iid && *depth == budget.depth && *information == budget.information
                })
        {
            return value.clone();
        }
        let value = settled_modifiers(game, registry, iid, budget);
        if let Ok(mut entries) = self.entries.try_borrow_mut() {
            entries.push((iid, budget.depth, budget.information, value.clone()));
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: CardDef = CardDef {
        number: "T-CACHE",
        card_type: CardType::Digimon,
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![BODY.number.into()]));
        game.players[0]
            .battle
            .push(Instance::new(2, vec![BODY.number.into()]));
        game
    }

    #[test]
    fn repeated_reads_reuse_folds_without_crossing_entities_or_queries() {
        let registry = Registry::new(vec![&BODY]);
        let mut game = game();
        query_board_cached(&game, 0, &registry, |board| {
            let (dp, first) = fold_count::measure(|| board.dp(&registry, 1).raw());
            let (again, second) = fold_count::measure(|| board.dp(&registry, 1).raw());
            assert_eq!(dp, Some(1000));
            assert_eq!(dp, again);
            assert!(first > 0);
            assert_eq!(
                second, 0,
                "same immutable query must reuse its settled answer"
            );
            let (_, other) = fold_count::measure(|| board.dp(&registry, 2));
            assert!(other > 0, "another entity needs its own settlement");
            let (_, different_information) =
                fold_count::measure(|| board.effective_colors(&registry, 1));
            assert!(
                different_information > 0,
                "DP does not prove colors have settled"
            );
        })
        .unwrap();
        game.players[0].battle[0].buffs.push(Buff::from_effect(
            BuffKind::Dp(2000),
            crate::DurationData::Permanent,
            None,
        ));
        let (dp, folds) = fold_count::measure(|| {
            query_board_cached(&game, 0, &registry, |board| board.dp(&registry, 1).raw()).unwrap()
        });
        assert_eq!(dp, Some(3000));
        assert!(
            folds > 0,
            "a later board/query must not reuse the old answer"
        );
    }

    #[test]
    fn a_scoped_cache_cannot_answer_for_a_different_game_or_registry() {
        static OTHER: CardDef = CardDef {
            dp: CardNumber::new(7000),
            ..BODY
        };
        let registry = Registry::new(vec![&BODY]);
        let other_registry = Registry::new(vec![&OTHER]);
        let game = game();
        let mut other_game = game.clone();
        other_game.players[0].battle[0]
            .buffs
            .push(Buff::from_effect(
                BuffKind::Dp(4000),
                crate::DurationData::Permanent,
                None,
            ));
        let cache = ReadCache::new(&game, &registry);
        let board = Board::full(&game, 0).with_read_cache(&cache);
        assert_eq!(board.dp(&registry, 1).raw(), Some(1000));
        assert_eq!(board.dp(&other_registry, 1).raw(), Some(7000));
        assert_eq!(
            Board::full(&other_game, 0)
                .with_read_cache(&cache)
                .dp(&registry, 1)
                .raw(),
            Some(5000)
        );
        assert_eq!(board.dp(&registry, 1).raw(), Some(1000));
    }

    #[test]
    fn warmed_queries_do_not_bypass_hidden_information_observation() {
        static PRIVATE: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    let delta = if ctx.game.own_hand().first().is_some_and(|card| card == "A") {
                        1000
                    } else {
                        2000
                    };
                    vec![Modifier::Dp(delta)]
                }),
            }],
            ..BODY
        };
        let registry = Registry::new(vec![&PRIVATE]);
        let mut game = game();
        game.players[0].hand.push("A".into());
        let cache = ReadCache::new(&game, &registry);
        let board = Board::full(&game, 0).with_read_cache(&cache);
        assert_eq!(board.dp(&registry, 1).raw(), Some(2000));
        let reads = ProbeReads::new(1, 0, 1, false);
        board.with_probe_reads(Some(&reads)).dp(&registry, 1);
        assert!(
            reads.stopped.get(),
            "the probe must still encounter the private hand read"
        );
    }

    #[test]
    fn successful_information_does_not_hide_an_unsettled_read() {
        static OSCILLATOR: CardDef = CardDef {
            dp: CardNumber::new(5000),
            persistent: &[
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::DpThresholdKeyword {
                        min_dp: 4000,
                        grants: &[Property::Blocker],
                    },
                },
                Persistent {
                    active_at: ActiveAt::Top,
                    scope: Scope::This,
                    turn: TurnScope::Always,
                    apply: PersistentApply::KeywordReader(|ctx| {
                        if ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker) {
                            vec![NonKeywordModifier::Dp(-2000)]
                        } else {
                            vec![]
                        }
                    }),
                },
            ],
            ..BODY
        };
        let registry = Registry::new(vec![&OSCILLATOR]);
        let game = game();
        let error = query_board_cached(&game, 0, &registry, |board| {
            board.effective_colors(&registry, 1);
            board.dp(&registry, 1);
            board.dp(&registry, 1);
        })
        .unwrap_err();
        assert_eq!(error, EngineFault::PersistentReadDidNotSettle { iid: 1 });
    }
}
