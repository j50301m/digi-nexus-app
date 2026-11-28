//! BT23-057 Gankoomon（ガンクゥモン） — Digimon / Black / Lv.6 / DP 11000 / play 11 / Mega / Data /
//!   [Holy Warrior]/[Royal Knight]/[CS].
//! Digivolve: Black·Red Lv.5: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS]
//!   trait: Cost 3.
//! [Effect]
//!   When this card would be played, by returning 3 cards with [Huckmon], [Sistermon] or [Jesmon]
//!     in their names from your trash to the top or bottom of the deck, reduce the play cost by 5.
//!   [On Play] [When Digivolving] You may play 1 [Hinukamuy] Token. (Digimon/White/6000 DP/
//!     ＜Alliance＞＜Reboot＞＜Blocker＞) Then, delete 1 of your opponent's Digimon with a play
//!     cost of 6 or less. For each of your other Digimon, add 3 to this effect's play cost maximum.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5322 — a "by" condition is all-or-nothing: returning only 2 cards can't meet it (the
//!   window needs the FULL 3 matching cards in the trash).
//!
//! - dual-colour digivolve line → TWO single-colour OR lines (§4-24); + the [CS] special line.
//!
//! References: §7-1.

use crate::card_query::catalog::bt23_057 as query;
use crate::cards::prelude::*;

/// The [Hinukamuy] Token registry key (`cards/BT23/BT23_Hinukamuy.rs`).
const TOKEN: &str = "BT23-Hinukamuy";

use crate::decision::prompt::catalog::bt23_057::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_057::MODE_DECK_BOTTOM;
use crate::decision::prompt::catalog::bt23_057::MODE_DECK_TOP;
use crate::decision::prompt::catalog::bt23_057::RETURN_GATE;
use crate::decision::prompt::catalog::bt23_057::RETURN_PICK;
use crate::decision::prompt::catalog::bt23_057::TOKEN_GATE;
use crate::decision::prompt::catalog::bt23_057::TOP_OR_BOTTOM;

/// "[Huckmon], [Sistermon] or [Jesmon] in their names" — the name-CONTAINS read (§2-3-1-3).
fn named_line(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_HUCKMON.matches(&d)
        || query::NAME_CONTAINS_2.matches(&d)
        || query::NAME_CONTAINS_JESMON.matches(&d)
}

/// `When::WouldBePlayed` (self-card hand window): pay 3 trash cards to the deck top/bottom → −5.
static WOULD_PLAY_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some((player, card)) = ctx.event.single_play() else {
            return false;
        };
        if *player != ctx.controller || card.as_str() != CARD.number {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: named_line,
            count: CostCardCount::Exact(3),
            position: CostPlacementPosition::Choose {
                prompt: &TOP_OR_BOTTOM,
                top: &MODE_DECK_TOP,
                bottom: &MODE_DECK_BOTTOM,
            },
            prompt: &RETURN_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(5)),
    }),
};

/// `[On Play]`/`[When Digivolving]`: optional [Hinukamuy] Token, then delete 1 opponent Digimon
/// with play cost ≤ 6 + 3×(your other Digimon after the token play).
fn token_then_delete(ctx: &Ctx) -> RunResult {
    if ctx.registry.get(TOKEN).is_some() && ctx.pick_yesno_prompt(&TOKEN_GATE)? {
        Ok(Outcome::then_sequence(
            vec![Op::CreateToken {
                player: ctx.controller,
                token: TOKEN.to_string(),
                count: 1,
            }],
            |ctx, _| delete_by_other_digimon_count(ctx),
        ))
    } else {
        delete_by_other_digimon_count(ctx)
    }
}

fn delete_by_other_digimon_count(ctx: &Ctx) -> RunResult {
    let others = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| Some(i.iid()) != ctx.self_iid.clone())
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .count() as i32;
    let cap = 6 + 3 * others;
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(cap),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT23-057",
    name: "ガンクゥモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 [Hinukamuy] Token. (Digimon/White/6000 DP/＜Alliance＞＜Reboot＞＜Blocker＞) Then, delete 1 of your opponent's Digimon with a play cost of 6 or less. For each of your other Digimon, add 3 to this effect's play cost maximum.",
                "【登場時】【進化時】「ヒヌカムイ」（デジモン・白・DP6000・≪連携≫≪再起動≫≪ブロッカー≫）トークン1体を登場できる。その後、登場コスト6以下の相手のデジモン1体を消滅させる。他の自分のデジモン1体ごとに、この効果の登場コスト上限+3。",
                "【登場時】【進化時】1隻「火神威」（數碼寶貝・白・DP6000・《聯手》《再起動》《格擋》）的指示物可以登場。之後，消滅對方1隻登場消耗值6以下的數碼寶貝。我方每有1隻其他的數碼寶貝，此效果的登場消耗值上限+3。",
                "【登场时】【进化时】可以登场1只“火神威”（数码宝贝·白色·DP6000·《联协》《重启》《阻挡者》）的替代卡。此后，消灭对方1只登场费用不高于6的数码宝贝。我方场上每存在1只其它的数码宝贝，此效果的登场费用上限+3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by returning 3 cards with [Huckmon], [Sistermon] or [Jesmon] in their names from your trash to the top or bottom of the deck, reduce the play cost by 5.",
                "このカードが登場するとき、自分のトラッシュから、名称に「ハックモン」/「シスタモン」/「ジエスモン」を含むカード3枚をデッキの上か下だけに戻すことで、支払う登場コスト-5。",
                "這張卡片登場時，從我方廢卡區中，將3張名稱包含「哈克獸」/「修女獸」/「傑斯獸」的卡片只放回卡組上面或下面，耗費登場消耗值-5。",
                "当此卡牌将要登场时，可从我方的废弃区中，将3张名称中包含“哈克兽”/“修女兽”/“杰斯兽”的卡牌仅放回到卡组最上方或最下方，并使需支付的登场费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_DISCOUNT_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| token_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| token_then_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt23_hinukamuy::CARD as HINUKAMUY;

    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_C9: CardDef = CardDef {
        number: "T-F9",
        name: "Foeninemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE_C7: CardDef = CardDef {
        number: "T-F7",
        name: "Foesevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    #[test]
    fn digivolve_lines_are_single_colour_or() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "§4-24 dual = two OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 3)
        );
    }

    // The full path: 3 [Huckmon]-named cards in the trash pay the −5 (11 → 6), then the [On Play]
    // token is created and the cost-9 opponent Digimon is deleted (cap 6 + 3×1 token = 9).
    #[test]
    fn discounted_play_token_and_capped_delete() {
        for blocked in [false, true] {
            let reg = Registry::new(vec![&CARD, &HINUKAMUY, &HUCK, &FOE_C9]);
            let mut g = base();
            g.cant_play_digimon_by_effect = blocked.then_some(0);
            g.players[0].hand = vec!["BT23-057".into()];
            g.players[0].trash = vec!["T-HUCK".into(), "T-HUCK".into(), "T-HUCK".into()];
            g.players[1].battle.push(inst(10, &["T-F9"]));
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand { player: 0, idx: 0 },
            );
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                if e.decision().unwrap().prompt.label.as_ref() == Some(&DELETE_PICK) {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == TOKEN))
                    );
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Bool(true),
                        )
                    } // return gate, then token gate
                    DecisionKind::ChooseMaterials { .. } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(vec![0, 1, 2]),
                        )
                    }
                    DecisionKind::ChooseCards { .. } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(vec![0, 1, 2]),
                        )
                    }
                    DecisionKind::ChooseMode { .. } => {
                        crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                    } // deck top
                    DecisionKind::ChooseDigimon { options, .. } => {
                        assert!(options.contains(&10), "cost 9 ≤ 6 + 3 (the token counts)");
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![10]),
                        )
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Number(options.len() as i32),
                        )
                    }
                    _ => crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Bool(true),
                    ),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(c.memory, 4, "11 − 5 = 6 paid (10 → 4)");
            assert!(
                c.players[0].trash.is_empty(),
                "the 3 [Huckmon] cards left the trash"
            );
            assert_eq!(c.players[0].deck.len(), 3, "they went to the deck (top)");
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == TOKEN)),
                !blocked
            );
            assert_eq!(
                c.players[1].battle.iter().any(|i| i.iid == 10),
                blocked,
                "a blocked token does not increase the cap to 9"
            );
        }
    }

    // [When Digivolving]: the identical token+delete body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_token_and_capped_delete() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &HINUKAMUY, &FOE_C9, &HUCK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT23-057".into()];
        g.players[0].deck = vec!["T-HUCK".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F9"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DELETE_PICK) {
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TOKEN))
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the token gate
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "cost 9 ≤ 6 + 3 (the token counts)");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-Hinukamuy")),
            "the [Hinukamuy] Token was played"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-9 Digimon deleted"
        );
    }

    // Q5322 gate + the cap without the token: only 2 matching trash cards → no discount window at
    // all; declining the token leaves the cap at 6, so a cost-7 opponent Digimon is untouchable.
    #[test]
    fn no_discount_under_three_cards_and_cap_without_token() {
        for foe in ["T-F7", "T-HUCK"] {
            let reg = Registry::new(vec![&CARD, &HINUKAMUY, &HUCK, &FOE_C7]);
            let mut g = base();
            g.players[0].hand = vec!["BT23-057".into()];
            g.players[0].trash = vec!["T-HUCK".into(), "T-HUCK".into()]; // only 2 — Q5322
            // The full cost 11 sends the memory to −1 (the turn passes) — stock both decks so the
            // follow-up draw phase never deck-outs into a distracting game end.
            g.players[0].deck = vec!["T-HUCK".into(), "T-HUCK".into()];
            g.players[1].deck = vec!["T-HUCK".into(), "T-HUCK".into()];
            g.players[1].battle.push(inst(10, &[foe]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut saw_return_gate = false;
            let mut saw_delete_pick = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                let d = e.decision().expect("d");
                if d.prompt.label.as_ref() == Some(&RETURN_GATE) {
                    saw_return_gate = true;
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(false))
                    } // decline the token
                    DecisionKind::ChooseDigimon { .. } => {
                        saw_delete_pick = true;
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert!(
                !saw_return_gate,
                "2 matching cards can't open the Q5322 window"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                saw_delete_pick,
                foe == "T-HUCK",
                "declining the token still deletes within cap 6"
            );
            let c = e.committed();
            assert_eq!(c.players[0].trash.len(), 2, "no cost was paid");
            assert_eq!(
                c.players[1].battle.iter().any(|i| i.iid == 10),
                foe == "T-F7"
            );
        }
    }
}
