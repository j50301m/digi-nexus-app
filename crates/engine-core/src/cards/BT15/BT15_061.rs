//! BT15-061 Guardromon（ガードロモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / digivolve Black 2 from Lv.3 /
//!   Champion / Virus / [Machine].
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] By trashing 1 card with the [Machine] or [Cyborg] trait in your
//!     hand, 1 of your Digimon can't be deleted by your opponent's effects until the end of their turn.
//!   [Your Turn] While your opponent has no Digimon, this Digimon can't attack.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_061::IMMUNE_PICK;
use crate::decision::prompt::catalog::bt15_061::TRASH_GATE;
use crate::decision::prompt::catalog::bt15_061::TRASH_PICK;

/// "a card with the [Machine] or [Cyborg] trait" (any card type).
fn machine_or_cyborg(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt15_061::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt15_061::TRAIT_EXACT_2.matches(&d)
}
/// `[Your Turn] While your opponent has no Digimon, this Digimon can't attack.` Read the opponent's
/// field Digimon via the static `matching` (no effective-DP/keyword filter → no recursion).
fn cant_attack_while_opp_empty_condition(pctx: &PersistentCtx) -> bool {
    pctx.matching(InstanceFilter::opponent_digimon()).is_empty()
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| machine_or_cyborg(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // The benefit (mandatory once paid): 1 of your Digimon can't be deleted by opponent
            // effects. §15-7-2: chosen only once the cost was actually paid; with no valid target
            // the benefit is empty.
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
    number: "BT15-061",
    name: "ガードロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Blocker],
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
            "[On Play] [When Digivolving] By trashing 1 card with the [Machine] or [Cyborg] trait in your hand, 1 of your Digimon can't be deleted by your opponent's effects until the end of their turn.",
            "【登場時】【進化時】自分の手札から、特徴に「マシーン型」/「サイボーグ型」を持つカード1枚を破棄することで、相手のターン終了まで、自分のデジモン1体は相手の効果では消滅しない。",
            "【登場時】【進化時】從我方手牌中，廢除1張擁有「機械型」/「生化型」特徵的卡片，並在對方回合結束前，我方1隻數碼寶貝不會因對方的效果而消滅。",
            "【登场时】【进化时】可从我方的手牌中，丢弃1张拥有“机械型”/“改造型”特征的卡牌，直到对方的回合结束为止，我方1只数码宝贝不会因对方的效果而被消灭。",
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
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: cant_attack_while_opp_empty_condition,
                grants: &[Modifier::Restrict(Restriction::Attack)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Reboot)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACHINE_HAND: CardDef = CardDef {
        number: "T-MCH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash a Machine card → grant a friendly Digimon the opponent-scoped deletion immunity.
    #[test]
    fn on_play_trashes_machine_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &MACHINE_HAND, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-061".into(), "T-MCH".into()];
        g.players[0].battle.push(inst(1, &["T-MCH"])); // an existing friendly Digimon to protect
        g.players[1].battle.push(inst(10, &["T-OPP"])); // so Guardromon isn't restricted later
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the Machine
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // protect iid 1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-MCH".to_string()),
            "the Machine card was trashed (cost)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the chosen friendly Digimon is undeletable by opponent effects"
        );
    }

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same trash-Machine-then-immunity effect, fired by digivolving.
    #[test]
    fn when_digivolving_trashes_machine_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC3, &MACHINE_HAND, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT15-061".into(), "T-MCH".into()];
        g.players[0].deck = vec!["T-S3".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"])); // so Guardromon isn't restricted later
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-MCH".to_string()),
            "the Machine card was trashed (cost)"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the chosen friendly Digimon is undeletable by opponent effects"
        );
    }

    // [Your Turn] while opponent has no Digimon → Guardromon can't attack.
    #[test]
    fn cant_attack_while_opponent_empty() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-061"]));
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 1, false);
        // opponent has NO Digimon → restricted.
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "no opponent Digimon → can't attack"
        );
        // give the opponent a Digimon → no longer restricted.
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "opponent has a Digimon → may attack"
        );
    }

    #[test]
    fn has_blocker() {
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // Scope: after the [On Play] grant, YOUR OWN effect still deletes the protected
    // Digimon inside the window — the printed text bars only the OPPONENT's effects. Revert the
    // grant to the unscoped `DeletionByEffects` → wrongly blocked → this fails. (The opponent-
    // blocked direction is `opponent_effect_deletion_blocked` below.)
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
        let reg = Registry::new(vec![&CARD, &MACHINE_HAND, &OPP, &OWN_DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-061".into(), "T-MCH".into()];
        g.players[0].battle.push(inst(1, &["T-MCH"])); // the Digimon to protect, then self-delete
        g.players[0].battle.push(inst(2, &["T-ODEL"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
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
        let mut protected = inst(1, &["BT15-061"]);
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

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
