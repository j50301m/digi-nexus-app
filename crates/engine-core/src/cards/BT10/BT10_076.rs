//! BT10-076 Troopmon（トループモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, Data,
//! [Undead]/[Bagra Army].
//! Digivolve: Purple Lv.3: cost 2.
//! Effect: [Opponent's Turn][Once Per Turn] When an opponent plays a Digimon or Tamer, by trashing 1
//!         of this Digimon's digivolution cards, gain 1 memory.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [Opponent's Turn] When an effect trashes this digivolution card, gain 1 memory.
//! Security: (none)
//!
//! Boxes:
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_076::TRASH_GATE;

/// Shared body for both the Digimon-play (`When::WhenPlayed`) and Tamer-play
/// (`When::WhenTamerPlayed`) halves: gate "opponent plays" on the controller's opponent's turn, then
/// the optional §15-7 "trash 1 of this Digimon's digivolution cards" cost → gain 1 memory.
fn opponent_plays_trash_for_memory_trigger(ctx: &Ctx) -> bool {
    ctx.game.turn() != ctx.controller
        && ctx
            .event
            .plays()
            .iter()
            .any(|play| play.player != ctx.controller)
}

static OPPONENT_PLAYS_TRASH_FOR_MEMORY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashSelfDigivolution {
        count: 1,
        prompt: &crate::ctx::CHOSEN_TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 1,
        }]))
    }),
});

/// inherited `[Opponent's Turn]` M1: when an effect trashes this digivolution card, gain 1 memory.
fn inherited_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() == owner {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: owner,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-076",
    prints_save: true,
    name: "トループモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::BAGRA_ARMY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an effect trashes this digivolution card, gain 1 memory.",
                "【相手のターン】このカードが効果で進化元から破棄されたとき、メモリー+1。",
                "【對方回合】此張卡片因效果而從進化元中被廢除時，記憶體+1。",
                "【对方的回合】当此卡牌因效果从进化源中被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent plays a Digimon or Tamer, by trashing 1 of this Digimon's digivolution cards, gain 1 memory.",
                "【相手のターン】[ターンに1回]相手のデジモンかテイマーが登場したとき、このデジモンの進化元を、選んで1枚破棄することでメモリー+1。",
                "【對方回合】［每回合1次］對方的數碼寶貝或馴獸師登場時，選擇並廢除1張此數碼寶貝的進化元卡並記憶體+1。",
                "【对方的回合】[每回合1次]当对方的数码宝贝或驯兽师登场时，可选择并丢弃此数码宝贝的1张进化源，并使内存值+1。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                opponent_plays_trash_for_memory_trigger,
            )),
            stages: &OPPONENT_PLAYS_TRASH_FOR_MEMORY_STAGES,
        };
        &[
            // "an opponent plays a DIGIMON" half (A4).
            BOX_0.at(When::WhenPlayed),
            // "an opponent plays a TAMER" half (M9).
            BOX_0.at(When::WhenTamerPlayed),
            Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| save_on_deletion(ctx),
                },
            ),
            Effect::new(
                When::ThisDigivolutionCardTrashed,
                EffectBox {
                    turn: TurnScope::OpponentTurn,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| inherited_trashed_gain_memory(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_DIGI: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: opponent plays a Digimon → trash 1 under-card → gain 1 memory.
    // An under-card that guards ITSELF from effect-trashing while it sits in a
    // digivolution stack ([X Antibody]'s inherited clause, `UnderCardGuard::NameIs`).
    static GUARDED_UNDER: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("X抗体") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2 / §15-7-3 (Q2006 / Q1923): the sole digivolution card is guarded, so the
    // "by trashing 1 of this Digimon's digivolution cards" cost was NOT performed ⇒ no memory.
    #[test]
    fn a_guarded_digivolution_card_withholds_the_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &GUARDED_UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["T-XAB", "BT10-076"]));
        g.players[1].hand = vec!["T-OPPD".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        let troop = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Troopmon survives");
        assert_eq!(
            troop.stack().len(),
            2,
            "the guarded digivolution card was NOT trashed"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem,
            "§15-7-3: the cost was not performed ⇒ no memory"
        );
    }

    #[test]
    fn opponent_plays_digimon_trash_for_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // p0's Troopmon WITH a digivolution card (the trash cost material).
        g.players[0].battle.push(stack(1, &["T-UND", "BT10-076"]));
        g.players[1].hand = vec!["T-OPPD".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // opt into the trash cost
        }
        let c = e.committed();
        assert!(crate::memory_from(c, 0) > before_mem, "p0 gained memory");
        let troop = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(troop.stack().len(), 1, "the digivolution card was trashed");
    }

    // [Opponent's Turn]: opponent plays a Tamer → the Tamer-play half also fires.
    #[test]
    fn opponent_plays_tamer_trash_for_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_TAMER, &UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["T-UND", "BT10-076"]));
        g.players[1].hand = vec!["T-OPPT".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        let c = e.committed();
        assert!(
            crate::memory_from(c, 0) > before_mem,
            "p0 gained memory off a Tamer play"
        );
    }

    static TAMER76: CardDef = CardDef {
        number: "T-TM76",
        name: "Tamermon76",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER76: CardDef = CardDef {
        number: "T-DEL76",
        name: "Deletermon76",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [On Deletion] <Save>: may place this card under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER76, &DELETER76]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["BT10-076"]));
        g.players[0].battle.push(stack(2, &["T-TM76"]));
        g.players[0].battle.push(stack(3, &["T-DEL76"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(tamer.stack().iter().any(|x| x == "BT10-076"));
    }

    // inherited [Opponent's Turn] `When::ThisDigivolutionCardTrashed` (M1): buried under a host;
    // an EFFECT deletes the whole stack on the OWNER's opponent's turn → gain 1 memory.
    #[test]
    fn inherited_gains_memory_when_trashed_by_effect_on_opponents_turn() {
        static HOST76: CardDef = CardDef {
            number: "T-HOST76",
            name: "Hostmon76",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static DEL76B: CardDef = CardDef {
            number: "T-DEL76B",
            name: "Delmon76B",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid: ctx.game.test_reference(1),
                                count: Declared::Fixed(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST76, &DEL76B]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack(1, &["BT10-076", "T-HOST76"]));
        g.players[1].battle.push(stack(9, &["T-DEL76B"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].trash.iter().any(|x| x == "BT10-076"));
        assert_eq!(c.memory, 1, "p0 gained 1 memory");
    }
}
