//! P-243 デジカムル — option; black; play 3; Lv None; DP None.
//! Form: None; Attribute: None; Traits: DM.
//! Digivolve: [].
//! effect: ≪使用条件《特徴「DM」》≫（指定のカードで色条件を無視できる）【メイン】自分の手札1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。【自分のターン開始時】相手のデジモンがいるなら、≪ディレイ≫。・自分のトラッシュから、特徴「DM」を持つデジモンカード1枚をデッキの上に戻すことで、自分のトラッシュから、特徴「DM」を持つ登場コスト3以下のカード1枚をコストを支払わず登場できる。
//! security_effect: 【セキュリティ】自分の手札/トラッシュから、特徴「DM」を持つ登場コスト3以下のカード1枚をコストを支払わず登場できる。
//! Q&A: Q6929.
use crate::card_query::catalog::p_243 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_243::*;

static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 2,
            },
            Op::PlaceThisOptionInBattle,
        ]))
    }),
});
static INNER: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| d.is_digimon_card() && query::DM.matches(&d),
        count: CostCardCount::Exact(1),
        prompt: &PICK,
        position: CostPlacementPosition::Top,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        play_one_card_from_zones(ctx, &[Zone::Trash], |d| {
            query::DM.matches(&d) && d.is_play_cost_at_most(3)
        })
    }),
});
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &INNER,
});

pub static CARD: CardDef = CardDef {
    number: "P-243",
    name: "デジカムル",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DM],
    use_requirement: Some(|d| query::WAIVER.matches(d)),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By trashing 1 card in your hand, ＜Draw 2＞. Then, place this card in the battle area.",
                "【メイン】自分の手札1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】廢除我方手牌1張，《2抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】可丢弃我方的1张手牌，并《抽2张卡》。此后，将此卡牌置于战斗区。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If your opponent has a Digimon, ＜Delay＞.・By returning 1 [DM] trait Digimon card from your trash to the top of the deck, you may play 1 play cost 3 or lower [DM] trait card from your trash without paying the cost.",
                "【自分のターン開始時】相手のデジモンがいるなら、≪ディレイ≫。・自分のトラッシュから、特徴「DM」を持つデジモンカード1枚をデッキの上に戻すことで、自分のトラッシュから、特徴「DM」を持つ登場コスト3以下のカード1枚をコストを支払わず登場できる。",
                "【我方回合開始時】若場上存在對方的數碼寶貝，《延遲》。・從我方廢卡區中，將1張擁有「DM」特徵的數碼寶貝卡放回卡組上面，從我方廢卡區中，1張擁有「DM」特徵登場消耗值3以下的卡片不需耗費消耗值即可登場。",
                "【我方的回合开始时】若对方的场上存在数码宝贝，则《延迟》。\n·可从我方的废弃区中，将1张拥有“DM”特征的数码宝贝卡牌放回到卡组最上方，并可以从我方的废弃区中，不支付费用登场1张拥有“DM”特征且登场费用不高于3的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 play cost 3 or lower [DM] trait card from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「DM」を持つ登場コスト3以下のカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「DM」特徵登場消耗值3以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“DM”特征且登场费用不高于3的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::staged(
            When::StartOf(Phase::Unsuspend),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    !ctx.all_digimons(Filter::opponent_digimon()).is_empty()
                })),
                stages: &DELAY_STAGE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Hand, Zone::Trash],
                        |d| query::DM.matches(&d) && d.is_play_cost_at_most(3),
                        &GATE,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static DM: CardDef = CardDef {
        number: "T537-L-DM",
        name: "DM",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static T: CardDef = CardDef {
        number: "T537-L-DMT",
        name: "DM Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::DM],
        ..CardDef::EMPTY
    };
    #[test]
    fn main_payment_gates_draw_and_then_placement() {
        for accept in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &DM, &T]);
            let mut g = setup();
            g.players[0].battle = vec![Instance::new(1, vec![DM.number.into()])];
            g.players[0].hand = vec![CARD.number.into(), FILL.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step, accept);
            assert_eq!(
                e.committed().players[0].battle.len(),
                if accept { 2 } else { 1 }
            );
            assert_eq!(
                e.committed().players[0].hand.len(),
                if accept { 2 } else { 1 }
            );
        }
    }
    #[test]
    fn own_turn_delay_returns_digimon_and_free_plays_different_dm_tamer() {
        let r = Registry::new(vec![&CARD, &FILL, &DM, &T]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].battle =
            vec![Instance::new(1, vec![CARD.number.into()]).with_effect_placement()];
        g.players[0].trash = vec![DM.number.into(), T.number.into()];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(T.number)
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .all(|c| c != T.number && c != DM.number)
        );
    }

    #[test]
    fn delay_returns_exact_physical_fee_to_deck_top_before_draw_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &DM, &T]);
        for player in [0, 1] {
            let mut g = setup();
            g.turn = 1 - player;
            g.memory = if player == 0 { -9 } else { 9 };
            g.players[player].battle =
                vec![Instance::new(1, vec![CARD.number.into()]).with_effect_placement()];
            g.players[player].trash = vec![DM.number.into(), T.number.into()];
            g.players[player].deck = vec![FILL.number.into(); 9];
            g.players[player].deck.push(DM.number.into());
            g.players[1 - player].battle = vec![Instance::new(20, vec![FILL.number.into()])];
            let mut e = Engine::new(g, &r);
            let before = serde_json::to_value(e.game()).expect("serialize physical identities");
            let fee = before["players"][player]["trash"][0]["identity"]["cid"].clone();
            let neighbor = before["players"][player]["deck"][9]["identity"]["cid"].clone();
            assert!(!fee.is_null());
            assert_ne!(fee, neighbor);
            let mut step = input(&mut e, &r, Ok(Action::Pass));
            assert_eq!(step, StepResult::AwaitDecision);
            let mut saw_top_before_draw = false;
            for _ in 0..48 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let live = serde_json::to_value(e.game()).expect("serialize pending board");
                let deck = live["players"][player]["deck"]
                    .as_array()
                    .expect("physical deck");
                if deck
                    .last()
                    .is_some_and(|card| card["identity"]["cid"] == fee)
                {
                    assert_eq!(deck.len(), 11);
                    assert!(e.game().players[player].hand.is_empty());
                    saw_top_before_draw = true;
                }
                let choice = crate::card_test_choices::first_complete_selection(
                    &e.decision().expect("actual pause").kind,
                );
                step = answer(&mut e, &r, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(e.refusals().is_empty());
            assert!(saw_top_before_draw);
            let after = serde_json::to_value(e.committed()).expect("serialize completed board");
            assert_eq!(after["players"][player]["hand"][0]["identity"]["cid"], fee);
            assert_eq!(
                after["players"][player]["deck"][9]["identity"]["cid"],
                neighbor
            );
            assert_eq!(e.committed().players[player].deck.len(), 10);
            assert_eq!(
                e.committed().players[player].hand,
                vec![DM.number.to_string()]
            );
            assert_eq!(
                e.committed().players[player].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(T.number)
            );
            assert_eq!(
                e.committed().players[player].trash,
                vec![CARD.number.to_string()]
            );
        }
    }

    static DM_TAMER: CardDef = CardDef {
        number: "T537-L-DM-TAMER",
        name: "DM waiver Tamer",
        card_type: CardType::Tamer,
        traits: &[TypeTrait::DM],
        ..CardDef::EMPTY
    };
    #[test]
    fn waiver_uses_own_breeding_dm_tamer_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &DM_TAMER]);
        for player in [0, 1] {
            for (owner, source, allowed) in [
                (player, &DM_TAMER, true),
                (player, &FILL, false),
                (1 - player, &DM_TAMER, false),
            ] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[owner].breeding = vec![Instance::new(1, vec![source.number.into()])];
                g.players[player].hand = vec![CARD.number.into(), FILL.number.into()];
                let mut e = Engine::new(g, &r);
                let action = Action::UseOption {
                    player,
                    hand_idx: 0,
                };
                assert_eq!(
                    legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&action),
                    allowed
                );
                if allowed {
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().memory, if player == 0 { 6 } else { -6 });
                    assert_eq!(e.committed().players[player].deck.len(), 8);
                    assert_eq!(e.committed().players[player].hand.len(), 2);
                    assert_eq!(
                        e.committed().players[player].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
    #[test]
    fn without_enemy_digimon_delay_does_not_open() {
        let r = Registry::new(vec![&CARD, &FILL, &DM, &T]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].battle =
            vec![Instance::new(1, vec![CARD.number.into()]).with_effect_placement()];
        g.players[0].trash = vec![DM.number.into(), T.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert_eq!(e.committed().players[0].trash.len(), 2);
    }

    #[test]
    fn security_resolves_through_real_check_and_preserves_receipt() {
        let r = Registry::new(vec![&CARD, &FILL, &DM, &T]);
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
        g.players[0].hand = vec![T.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(T.number)
        );
    }
}
