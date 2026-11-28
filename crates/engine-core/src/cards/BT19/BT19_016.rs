//! BT19-016 Gaossmon（ガオスモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus /
//!   [Reptile] [Blue Flare].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] [On Deletion] By placing 1 [Blue Flare] trait Digimon card from your hand under
//!           any of your Tamers, ＜Draw 1＞.
//! Inherited: (none)
//! Security: (none)
//!
//! - ONE body on TWO self-triggers — `When::OnPlay` AND `When::OnDeletion` (the deleted card's own
//!   `[On Deletion]`, dispatched to its owner with `iid: None`; the body never reads `self_iid`).
//! - The §15-7 "by placing 1 [Blue Flare] Digimon card from your hand under any of your Tamers" is an
//!   optional cost: a labeled yes/no gate offered only when BOTH a hand [Blue Flare] Digimon AND a
//!   battle-area Tamer exist; opting in places it (`Op::PlaceUnderTamerFromHand`) and ＜Draw 1＞ (the
//!   BT12-074 idiom). [Blue Flare] is read via the §A7 `base_traits` view.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_016::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_016::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_016::TAMER_PICK;

/// A [Blue Flare] trait Digimon card.
fn blue_flare_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt19_016::TRAIT_EXACT_1.matches(&d)
}

static PLACE_BLUE_FLARE_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(blue_flare_digimon),
        card_prompt: &PLACE_PICK,
        host: CostPlacementHost::OwnTamer(&TAMER_PICK),
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT19-016",
    name: "ガオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [On Deletion]",
            "【登場時】【消滅時】",
            "【登場時】【消滅時】",
            "【登场时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [On Deletion] By placing 1 [Blue Flare] trait Digimon card from your hand under any of your Tamers, ＜Draw 1＞.",
            "【登場時】【消滅時】自分の手札から、特徴に「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置くことで、≪1ドロー≫。",
            "【登場時】【消滅時】從我方手牌中，將1張擁有「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面，《1抽》。",
            "【登场时】【消灭时】可从我方的手牌中，将1张拥有“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师的下方，并《抽1张卡》。",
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
                stages: &PLACE_BLUE_FLARE_DRAW_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_BLUE_FLARE_DRAW_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_FLARE: CardDef = CardDef {
        number: "T-BF",
        name: "フレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "蒼沼キリハ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a [Blue Flare] Digimon from hand under a Tamer → ＜Draw 1＞.
    #[test]
    fn on_play_places_blue_flare_under_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-016".into(), "T-BF".into()];
        g.players[0].battle.push(inst(1, &["T-TM"]));
        g.players[0].deck = vec!["DRAWME".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "DRAWME"), "drew 1");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "[Blue Flare] placed under the Tamer"
        );
    }

    // [On Deletion]: the same body fires when Gaossmon is deleted.
    #[test]
    fn on_deletion_places_blue_flare_under_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE, &TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn deletes p0's Gaossmon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-016"])); // Gaossmon
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer
        g.players[0].hand = vec!["T-BF".into()];
        g.players[0].deck = vec!["DRAWME".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Gaossmon deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "DRAWME"),
            "drew 1 from [On Deletion]"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "[Blue Flare] placed under the Tamer"
        );
    }
}
