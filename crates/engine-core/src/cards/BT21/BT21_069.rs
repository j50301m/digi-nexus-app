//! BT21-069 GulusGammamon（グルスガンマモン） — Digimon / Purple·Red / Lv.4 / DP 6000 / play 6 / Champion / Virus /
//!   [Dragonkin].
//! Digivolve: Purple·Red Lv.3: Cost 3 (the two single-colour OR lines, §4-24). PLUS [Special
//!   Digivolution Condition] [Digivolve] [Gammamon]: Cost 2.
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [When Digivolving] By placing 1 Digimon card with [Gammamon] in its name from your hand
//!     or trash as this Digimon's bottom digivolution card, delete 1 of your opponent's level 4 or
//!     lower Digimon.
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! [Security] (the [Security] box above)
//! (no official Q&A)

use crate::card_query::catalog::bt21_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_069::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_069::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_069::PLACE_PICK;

fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: |d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GAMMAMON.matches(&d)
        },
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        // "delete 1 of your opponent's level 4 or lower Digimon" — forced pick when one exists.
        let Some(t) = ctx
            .pick_from_iids_prompt(
                ctx.all_digimons(Filter::opponent_digimon().max_level(4)),
                1,
                1,
                &DELETE_PICK,
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT21-069",
    name: "グルスガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gammamon]: Cost 2.
        DigivolveReq {
            name_exact: Some("ガンマモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 Digimon card with [Gammamon] in its name from your hand or trash as this Digimon's bottom digivolution card, delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】自分の手札/トラッシュから、名称に「ガンマモン」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從我方手牌/廢卡區中，將1張名稱包含「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】可从我方的手牌/废弃区中，将1张名称中包含“伽马兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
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
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAMMAMON: CardDef = CardDef {
        number: "T-GAM",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガンマモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    // [On Play]: place a [Gammamon] from hand under self → delete a level-≤4 opponent Digimon.
    #[test]
    fn on_play_place_gammamon_then_delete() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &SRC, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8; // play cost 6
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-069".into(), "T-GAM".into()];
        g.players[1].battle.push(inst(10, &["T-FOE4"])); // level 4 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "level-≤4 opponent deleted"
        );
        // The [Gammamon] was placed as a bottom digivolution card under the played GulusGammamon.
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-069"))
            .unwrap();
        assert!(
            me.stack().iter().any(|x| x == "T-GAM"),
            "[Gammamon] placed under self"
        );
    }

    // [Security]: play this card without paying the cost, at the end of the battle.
    #[test]
    fn security_plays_at_end_of_battle() {
        static BIG: CardDef = CardDef {
            number: "T-BG69",
            name: "Bigmon69",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) attacks p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-BG69"])); // p1 attacker, DP 9000
        g.players[0].security = vec!["BT21-069".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-069")),
            "GulusGammamon was played from security at the end of the battle"
        );
    }

    // [When Digivolving]: place a [Gammamon] from hand under self → delete a level-≤4 opponent
    // Digimon (separate effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_place_gammamon_then_delete() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &SRC, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT21-069".into(), "T-GAM".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE4"])); // level 4 → deletable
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "level-≤4 opponent deleted on digivolve"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            me.stack().iter().any(|x| x == "T-GAM"),
            "[Gammamon] placed under self"
        );
    }

    // inherited ＜Retaliation＞ when buried.
    #[test]
    fn inherited_retaliation_when_buried() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-069", "T-GAM"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "inherited ＜Retaliation＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
