//! EX12-070 Sanmyojin Arrival（三明神光臨） — Option / Yellow·Green·Blue / use cost 3 / [Shambala]/[TB].
//! [Effect]
//!   ＜Use Req. ([TB] trait)＞ (Specified cards let you ignore color requirements.)
//!   [Main] By trashing 1 [TB] trait card from your hand, ＜Draw 2＞. After, place this card in
//!     the battle area.
//!   [All Turns] When any of your level 5 or higher [TB] trait Digimon would leave the battle
//!     area, ＜Delay＞.
//!     ・You may play 1 [Sanmyojin] trait Digimon card from your hand without paying the cost.
//! [Security]
//!   [Security] Activate this card's [Main] effects.
//! Q&A: Q6883, Q6884, Q6885.

use crate::card_query::catalog::ex12_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_070::BY_GATE;
use crate::decision::prompt::catalog::ex12_070::BY_PICK;
use crate::decision::prompt::catalog::ex12_070::DELAY_GATE;
use crate::decision::prompt::catalog::ex12_070::DELAY_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex12_070::PRINTED_1.matches(card)
}

/// `[Main]` (also the `[Security]` route): by trashing 1 [TB] hand card → ＜Draw 2＞ + place
/// this card in the battle area (Q6883: no trash ⇒ neither happens).
static MAIN_TRASH_DRAW_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&BY_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::ex12_070::PRINTED_1.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &BY_PICK,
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

/// The [Sanmyojin] Digimon cards in hand, with their hand indices.
fn sanmyojin_hand_cards(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex12_070::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// In-battle `[All Turns]` would-leave OBSERVER: your lv≥5 [TB] Digimon would leave (any
/// cause) → ＜Delay＞ (trash this Option) + free play of 1 [Sanmyojin] Digimon from hand.
/// The leave itself PROCEEDS (this is an observer, never a prevent).
const WOULD_LEAVE_DELAY_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            (true)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && (d.is_digimon
                            && d.matches_trait(&query::PRINTED_1)
                            && d.level().matches(|level| level >= 5))
                })
        }) {
            return false;
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = sanmyojin_hand_cards(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_PICK),
                )?
                .first()
                .and_then(|&pick| cands.get(pick).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-070",
    name: "三明神光臨",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Green, Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::SHAMBALA, crate::TypeTrait::TB],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] By trashing 1 [TB] trait card from your hand, ＜Draw 2＞. After, place this card in the battle area.",
                "【メイン】自分の手札から、特徴「TB」を持つカード1枚を破棄することで、≪2ドロー≫。さらに、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，廢除1張擁有「TB」特徵的卡片，《2抽》。而且，將這張卡片放置在戰鬥區。",
                "【主要】可从我方的手牌中，丢弃1张拥有“TB”特征的卡牌，并《抽2张卡》。接着，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your level 5 or higher [TB] trait Digimon would leave the battle area, ＜Delay＞.・You may play 1 [Sanmyojin] trait Digimon card from your hand without paying the cost.",
                "【お互いのターン】特徴「TB」を持つLv.5以上の自分のデジモンがバトルエリアを離れるとき、≪ディレイ≫。・自分の手札から、特徴「三明神」を持つデジモンカード1枚をコストを支払わず登場できる。",
                "【雙方回合】我方擁有「TB」特徵Lv.5以上的數碼寶貝即將離開戰鬥區時，《延遲》。・從我方手牌中，1張擁有「三明神」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当我方拥有“TB”特征且Lv.5或更高等级的数码宝贝将要离开战斗区时，《延迟》。\n·可以从我方的手牌中，不支付费用登场1张拥有“三明神”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): by-trash → draw 2 + place in battle.
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_TRASH_DRAW_PLACE_STAGES,
        }),
        // In-battle [All Turns] would-leave ＜Delay＞ observer.
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_DELAY_PLAY_STAGES,
            },
        ),
        // [Security]: "Activate this card's [Main] effects" — the same main body.
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_TRASH_DRAW_PLACE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A lv.5 [TB] Yellow Digimon: the waiver source, the by-trash fodder AND the leaver.
    static TB5: CardDef = CardDef {
        number: "T-TB570",
        name: "T-TB570",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    // The free-play payload: a [Sanmyojin] trait Digimon.
    static SANMYO: CardDef = CardDef {
        number: "T-SANMYO70",
        name: "T-SANMYO70",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SANMYOJIN, crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    static VAN: CardDef = CardDef {
        number: "T-VAN70",
        name: "T-VAN70",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 1 (the would-leave cause).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL70",
        name: "T-OPPDEL70",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [Main]: by-trash a [TB] hand card → draw 2 + the Option lands in the battle area.
    #[test]
    fn main_by_trash_draws_two_and_places() {
        let reg = Registry::new(vec![&CARD, &TB5, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-TB570"])); // ＜Use Req.＞ + §4-22 yellow source
        g.players[0].hand = vec!["EX12-070".into(), "T-TB570".into()];
        g.players[0].deck = vec!["T-VAN70".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TB570"),
            "the [TB] hand card was trashed as the by-cost"
        );
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 2＞");
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "2 drawn (option + fodder left the hand)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-070")),
            "the Option was placed in the battle area"
        );
        assert_eq!(crate::memory_from(c, 0), 5 - 3, "paid the use cost 3");
    }

    // [All Turns] ＜Delay＞: an opponent effect would delete your lv.5 [TB] Digimon → trash
    // this Option + free-play the [Sanmyojin]; the leaver STILL leaves (observer, not prevent).
    #[test]
    fn would_leave_delay_plays_sanmyojin_and_leave_proceeds() {
        let reg = Registry::new(vec![&CARD, &TB5, &SANMYO, &OPP_DELETER]);
        let mut g = game();
        g.turn = 1; // [All Turns] — the opponent acts
        g.players[0].battle.push(inst(1, &["T-TB570"])); // the lv.5 [TB] leaver
        g.players[0]
            .battle
            .push(inst(5, &["EX12-070"]).with_effect_placement()); // placed on a prior turn
        g.players[0].hand = vec!["T-SANMYO70".into()];
        g.players[1].battle.push(inst(10, &["T-OPPDEL70"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the leave PROCEEDED (observer, never a prevent)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TB570"),
            "the deleted [TB] Digimon landed in the trash"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5)
                && c.players[0].trash.iter().any(|x| x == "EX12-070"),
            "the Option was trashed as the ＜Delay＞ cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SANMYO70")),
            "the [Sanmyojin] Digimon was played for free"
        );
    }

    // §15-7-5 (裁決 99): the [Sanmyojin] to play is the payload, so an empty hand does not close
    // the ＜Delay＞ gate — the Option is still trashed as the cost.
    #[test]
    fn the_delay_gate_is_offered_with_no_sanmyojin_in_hand() {
        let reg = Registry::new(vec![&CARD, &TB5, &SANMYO, &OPP_DELETER]);
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["T-TB570"])); // the lv.5 [TB] leaver
        g.players[0]
            .battle
            .push(inst(5, &["EX12-070"]).with_effect_placement()); // placed on a prior turn
        g.players[0].hand = vec![]; // nothing to play
        g.players[1].battle.push(inst(10, &["T-OPPDEL70"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
                assert!(e.game().players[0].battle.iter().any(|i| i.iid == 5));
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        assert!(e.game().players[0].battle.iter().any(|i| i.iid == 5));
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ cost was offered as a labeled gate");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5)
                && c.players[0].trash.iter().any(|x| x == "EX12-070"),
            "the Option really was trashed as the ＜Delay＞ cost"
        );
    }

    // Box coverage: [Security] (effect[2]), the POSITIVE case — the sibling test below
    // only proves the box ran and did NOTHING (Q6883, no [TB] in hand); this drives the actual
    // trash/draw/placement ops via the same `main_trash_draw_place` handler.
    #[test]
    fn security_with_tb_in_hand_trashes_draws_and_places() {
        let reg = Registry::new(vec![&CARD, &TB5, &VAN]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[0].hand = vec!["T-TB570".into()];
        g.players[0].security = vec!["EX12-070".into()];
        g.players[0].deck = vec!["T-VAN70".into(); 3];
        g.players[1].battle.push(inst(1, &["T-VAN70"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TB570"),
            "the [TB] hand card was trashed as the by-cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-070")),
            "the checked Option was placed in the battle area"
        );
    }

    // [Security] route + Q6883: no [TB] in hand → the by is unpayable → NO draw, NO placement
    // (the checked Option just goes to the trash).
    #[test]
    fn security_without_tb_in_hand_places_nothing() {
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-VAN70"]));
        g.players[0].security = vec!["EX12-070".into()];
        g.players[0].deck = vec!["T-VAN70".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-070")),
            "Q6883: no [TB] trash → no placement"
        );
        assert_eq!(c.players[0].deck.len(), 3, "Q6883: no [TB] trash → no draw");
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX12-070"),
            "the checked Option went to the trash (§13-1-8-4)"
        );
    }
}
