//! BT10-072 Soundbirdmon（サウンドバードモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Avian].
//! Digivolve: Purple Lv.2: cost 0.
//! Effect: [When Attacking] By placing 1 purple Digimon card from your hand under one of your Tamers,
//!         ＜Draw 1＞.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [Opponent's Turn] When an effect trashes this digivolution card, gain 1 memory.
//! Security: (none)
//!
//! Boxes:
//!
//! References: §15-7, §4-4-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_072::CARD_PICK;
use crate::decision::prompt::catalog::bt10_072::PLACE_GATE;
use crate::decision::prompt::catalog::bt10_072::TAMER_PICK;

fn purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Purple)
}

static WHEN_ATTACKING_PLACE_FOR_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(purple_digimon),
        card_prompt: &CARD_PICK,
        host: CostPlacementHost::OwnTamer(&TAMER_PICK),
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

/// inherited `[Opponent's Turn]` M1: when an effect trashes this digivolution card, gain 1 memory.
fn inherited_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Opponent's Turn]" — only on the card owner's opponent's turn (i.e. not the owner's own turn).
    if ctx.game.turn() == owner {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: owner,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-072",
    prints_save: true,
    name: "サウンドバードモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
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
            registrations: &[2],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By placing 1 purple Digimon card from your hand under one of your Tamers, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】自分の手札から、紫のデジモンカード1枚を自分のテイマーの下に置くことで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】從我方手牌中，將1張紫色的數碼寶貝卡放置在我方的馴獸師下面，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】可从我方的手牌中将1张紫色数码宝贝卡牌置于我方驯兽师的下方，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_PLACE_FOR_DRAW_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: place a purple Digimon from hand under a Tamer → draw 1.
    #[test]
    fn when_attacking_places_purple_under_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &TAMER, &PURPLE3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-072"], false)); // attacker (Rush not needed; entered earlier turn)
        g.players[0].battle.push(inst(2, &["T-TAM"], false)); // a Tamer
        g.players[0].hand = vec!["T-PUR".into()];
        g.players[0].deck = vec!["T-PUR".into(); 3];
        g.players[0].battle[0].entered_turn = 0;
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Drew 1 (hand started 1, placed 1 under Tamer = 0, then drew 1 = 1).
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "placed 1, drew 1 → net same"
        );
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().iter().any(|x| x == "T-PUR"),
            "purple Digimon placed under the Tamer"
        );
    }

    // [On Deletion] ＜Save＞: when deleted by an effect, place this card under a Tamer (not trashed).
    #[test]
    fn on_deletion_save_places_self_under_tamer() {
        // A p1 deleter `[Main]` to drive the deletion through the Engine (so the ＜Save＞ gate is
        // answerable).
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can ActivateMain
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-072"], false));
        g.players[0].battle.push(inst(2, &["T-TAM"], false));
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // opt into ＜Save＞ (single Tamer auto-picked)
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Digimon left the battle area"
        );
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().iter().any(|x| x == "BT10-072"),
            "＜Save＞ placed this card under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT10-072"),
            "it was NOT trashed"
        );
    }

    // inherited [Opponent's Turn] `When::ThisDigivolutionCardTrashed` (M1): BT10-072 buried as a
    // digivolution card under a host; an EFFECT deletes the whole host stack on the OWNER's
    // opponent's turn → this digivolution card is trashed by the effect → gain 1 memory.
    #[test]
    fn inherited_gains_memory_when_trashed_by_effect_on_opponents_turn() {
        static HOST72: CardDef = CardDef {
            number: "T-HOST72",
            name: "Hostmon72",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static DEL72: CardDef = CardDef {
            number: "T-DEL72",
            name: "Delmon72",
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
        let reg = Registry::new(vec![&CARD, &HOST72, &DEL72]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — the OPPONENT of p0 (BT10-072's owner)
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        // BT10-072 buried under a host, owned by p0.
        g.players[0]
            .battle
            .push(inst(1, &["BT10-072", "T-HOST72"], false));
        g.players[1].battle.push(inst(9, &["T-DEL72"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host remains after direct digivolution-card trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT10-072"),
            "trashed as a digivolution card"
        );
        assert_eq!(
            c.memory, 1,
            "p0 (the digivolution card's owner) gained 1 memory on the p0-signed axis"
        );
    }
}
