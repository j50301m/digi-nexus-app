//! EX8-048 Landramon（ランドラモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Mineral]/[LIBERATOR].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Close] from your hand without
//!     paying the cost.
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete
//!     1 of your opponent's Digimon with a play cost of 4 or less.
//! [Security] (none)
//!
//! - digivolve: only the printed Black Lv.3 cost-2 line (mono-black, no SDC per oracle).
//!
//! - The inherited trigger checks the original host traits captured before trashing.

use crate::card_query::catalog::ex8_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_048::DELETE_PICK;
use crate::decision::prompt::catalog::ex8_048::PLAY_CLOSE_GATE;

/// A card named [Close] (alias-aware, §A7).
fn close_card(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// Count of the controller's field Tamers (a Tamer sits in the battle zone as an instance whose top
/// card is a Tamer; BT11-016 idiom).
fn my_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[When Digivolving]`: if you have ≤1 Tamer, you may play 1 [Close] from hand free.
fn when_digivolving_play_close(ctx: &ActivationCtx) -> RunResult {
    if my_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], close_card, &PLAY_CLOSE_GATE)
}

/// inherited M1 reactor: when an effect trashes this card from a digivolution stack, delete 1 opponent
/// Digimon with play cost ≤ 4.
fn inherited_trashed_delete(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(4));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-048",
    name: "ランドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Close] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「クローズ」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「克洛茲」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“克洛兹”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play_close(ctx),
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    trashed_from_host_with_traits(
                        ctx,
                        &[
                            &crate::card_query::catalog::ex8_048::TRAIT_EXACT_1,
                            &crate::card_query::catalog::ex8_048::TRAIT_EXACT_2,
                        ],
                    )
                })),
                run: |ctx| inherited_trashed_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Close] Option card in hand (the play target).
    static CLOSE: CardDef = CardDef {
        number: "T-CLOSE",
        name: "クローズ",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The Lv.3 base Landramon digivolves over.
    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A field Tamer (for the ≤1-Tamer gate).
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    // A [Rock]-trait Lv.5 host over Landramon (for the trash reactor).
    static ROCK_HOST: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that trashes the bottom digivolution card (index 0 = Landramon) of iid 1.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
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
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with 0 Tamers: play a [Close] from hand free. Driven through the engine.
    // Revert-sensitive: without the body the [Close] stays in hand.
    #[test]
    fn when_digivolving_plays_close_with_no_tamer() {
        let reg = Registry::new(vec![&CARD, &CLOSE, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BASE3"])); // the base to digivolve
        g.players[0].hand = vec!["EX8-048".into(), "T-CLOSE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-CLOSE"),
            "the [Close] was played from hand for free"
        );
    }

    // [When Digivolving] with 2 Tamers: the ">1 Tamer" gate is off → no [Close] play offered.
    #[test]
    fn no_close_play_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &CLOSE, &BASE3, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BASE3"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"])); // 2 Tamers on the field
        g.players[0].battle.push(inst(3, &["T-TAMER"]));
        g.players[0].hand = vec!["EX8-048".into(), "T-CLOSE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CLOSE"),
            ">1 Tamer → the [Close] stays in hand (clause off)"
        );
    }

    // Inherited: an effect trashes Landramon from a digivolution stack → delete 1 opponent ≤4.
    #[test]
    fn effect_trash_deletes_opponent_le4() {
        let reg = Registry::new(vec![&CARD, &ROCK_HOST, &TRASHER, &OPP4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX8-048", "T-ROCK"])); // Landramon at stack index 0
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX8-048")),
            "Landramon was trashed from the digivolution cards"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4 opponent Digimon was deleted by the reactor"
        );
    }
}
