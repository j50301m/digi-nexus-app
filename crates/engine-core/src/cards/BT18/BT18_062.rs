//! BT18-062 Gladimon（グラディモン） — Digimon / Black / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine / [Warrior].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] [On Play] [When Digivolving] By trashing 1 card with [Knightmon] in its text in your hand,
//!   until the end of your opponent's turn, 1 of your Digimon can't be deleted by your opponent's
//!   effects.
//! [Inherited] [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_062::IMMUNE_PICK;
use crate::decision::prompt::catalog::bt18_062::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_062::TRASH_PICK;

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::bt18_062::TEXT_KNIGHTMON.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // "1 of your Digimon can't be deleted by your opponent's effects until end of their
            // turn." §15-7-2: chosen only once the cost was actually paid; with no Digimon to
            // protect the cost still stays paid.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNE_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![target],
                // "can't be deleted by your OPPONENT's effects" — opponent-source-scoped.
                immunity: Immunity::DeletionByOpponentEffects,
                duration: until_their_turn_end(ctx),
            }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT18-062",
    name: "グラディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WARRIOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By trashing 1 card with [Knightmon] in its text in your hand, until the end of your opponent's turn, 1 of your Digimon can't be deleted by your opponent's effects.",
            "【登場時】【進化時】自分の手札から、「ナイトモン」の記述があるカード1枚を破棄することで、相手のターン終了まで、自分のデジモン1体は相手の効果で消滅しない。",
            "【登場時】【進化時】從我方手牌中，廢除1張有記載「騎士獸」的卡片，在對方回合結束前，我方1隻數碼寶貝不會因對方的效果而消滅。",
            "【登场时】【进化时】可从我方的手牌中，丢弃1张记述有“骑士兽”的卡牌，直到对方的回合结束为止，我方的1只数码宝贝不会因对方效果而被消灭。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHTMON: CardDef = CardDef {
        number: "T-KNT",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash a [Knightmon] card → grant the opponent-scoped deletion immunity to a chosen Digimon.
    #[test]
    fn on_play_trashes_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-062".into(), "T-KNT".into()];
        g.players[0].battle.push(inst(1, &["T-ALLY"])); // the Digimon to protect
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().filter(|&i| i == 1).collect(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-KNT"),
            "the [Knightmon] cost card was trashed"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the chosen Digimon gained the opponent-scoped deletion immunity"
        );
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve.
    #[test]
    fn when_digivolving_trashes_and_grants_immunity() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &ALLY, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT18-062".into(), "T-KNT".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // the Digimon to protect
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().filter(|&i| i == 2).collect(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-KNT"),
            "the [Knightmon] cost card was trashed"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the chosen Digimon gained the opponent-scoped deletion immunity"
        );
    }

    // No [Knightmon]-text card in hand → the cost is unpayable → no immunity.
    #[test]
    fn no_cost_card_no_grant() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-062".into(), "T-ALLY".into()];
        g.players[0].battle.push(inst(1, &["T-ALLY"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "no immunity granted (cost unpayable)"
        );
    }

    // Inherited [All Turns] +1000 DP.
    #[test]
    fn inherited_grants_plus_1000() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-062", "T-KNT"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "inherited +1000 DP (7000 + 1000)"
        );
    }

    // Scope: after the [On Play] grant, YOUR OWN effect still deletes the protected
    // Digimon inside the window — the printed text bars only the OPPONENT's effects. Revert the
    // grant to the unscoped `DeletionByEffects` → wrongly blocked → this fails.
    #[test]
    fn own_effect_still_deletes_protected_digimon() {
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &ALLY, &OWN_DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-062".into(), "T-KNT".into()];
        g.players[0].battle.push(inst(1, &["T-ALLY"])); // protected, then own-deleted
        g.players[0].battle.push(inst(2, &["T-ODEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().filter(|&i| i == 1).collect(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the window is live before the own-side deletion attempt"
        );
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "YOUR OWN effect still deletes the protected Digimon inside the window"
        );
    }

    // The opponent-blocked direction (review, Lens 3): with the scoped immunity live,
    // the OPPONENT's delete effect is blocked. Seeded-buff (the grant type itself is pinned by
    // the grant tests above); disable the scoped arm in `protected_from_deletion` → this fails.
    #[test]
    fn opponent_effect_deletion_blocked() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-XDEL",
            name: "OppDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts (the "until the end of their turn" window)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        let mut protected = inst(1, &["BT18-062"]);
        protected.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(protected);
        g.players[1].battle.push(inst(10, &["T-XDEL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 10 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the OPPONENT's delete effect is blocked by the scoped immunity"
        );
    }
}
