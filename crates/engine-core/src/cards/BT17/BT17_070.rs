//! BT17-070 Gulfmon（ガルフモン） — Digimon / Purple / Lv.6 / DP 11000 / play 12 / Mega / Virus / [Dark Animal].
//! Digivolve: Purple Lv.5: Cost 3.
//! Special Digivolution Condition: [Digivolve] Lv.5 w/[Dark Masters] in text: Cost 3
//! Effect: [On Play] [When Digivolving] By placing 1 level 5 card with [Dark Masters] in its text from
//!           your hand or trash as this Digimon's bottom digivolution card, delete 1 of your
//!           opponent's level 5 or lower Digimon.
//!         [When Attacking] By returning 7 cards from your opponent's trash to the bottom of the deck,
//!           unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q2835 — the [On Play] place-then-delete can be used even when the opponent has NO Lv≤5 Digimon
//!     (the place still happens; the delete simply finds no target).
//!   Q2836 — the [When Attacking] may return a Digi-Egg card from the opponent's trash (it then goes
//!     to the bottom of the Digi-Egg deck — handled by the return op, not this card).
//!
//! - effect[0]/[1] `[On Play]` + `[When Digivolving]` (same body): "by placing 1 Lv.5 [Dark Masters]-
//!   text card from hand or trash as the BOTTOM digivolution card" (the §15-7 cost) delete 1 of the
//!   opponent's Lv≤5 Digimon. The place is the gate (Q2835: usable with no delete target). If no Lv.5
//!   [Dark Masters]-text card exists in hand/trash, the whole effect can't pay its cost → no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_070::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_070::PLACE_GATE;
use crate::decision::prompt::catalog::bt17_070::PLACE_PICK;
use crate::decision::prompt::catalog::bt17_070::UNSUSPEND_GATE;

/// "1 level 5 card with [Dark Masters] in its text."
fn lv5_dark_masters_text(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(5)
        && crate::card_query::catalog::bt17_070::TEXT_DARKMASTERS.matches(&d)
}

static PLACE_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: lv5_dark_masters_text,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        {
            // Then "delete 1 of your opponent's level 5 or lower Digimon" (Q2835: optional target).
            let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(5),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        }
    }),
});

use crate::decision::prompt::catalog::bt17_070::RETURN_SEVEN_PICK;
static WHEN_ATTACKING_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        opponent: true,
        accept: |_| true,
        count: CostCardCount::Exact(7),
        auto_all: true,
        prompt: &RETURN_SEVEN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-070",
    name: "ガルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Dark Masters] in text: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::DarkMasters),
            ..DigivolveReq::EMPTY
        },
    ],

    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 level 5 card with [Dark Masters] in its text from your hand or trash as this Digimon's bottom digivolution card, delete 1 of your opponent's level 5 or lower Digimon.",
                "【登場時】【進化時】自分の手札/トラッシュから、「ダークマスターズ」の記述があるLv.5のカード1枚をこのデジモンの進化元の下に置くことで、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從我方手牌/廢卡區中，將1張有記載「黑暗四天王」Lv.5的卡片放置在此數碼寶貝的進化元下面，並消滅對方1隻Lv.5以下的數碼寶貝。",
                "【登场时】【进化时】可从我方的手牌/废弃区中，将1张记述有“黑暗四天王”的Lv.5卡牌置于此数码宝贝的进化源最下方，并消灭对方1只等级不高于Lv.5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By returning 7 cards from your opponent's trash to the bottom of the deck, unsuspend this Digimon.",
                "【アタック時】相手のトラッシュのカード7枚をデッキの下に戻すことで、このデジモンをアクティブにする。",
                "【攻擊時】將對方7張廢卡區的卡片放回卡組下面，將此數碼寶貝置為活動狀態。",
                "【攻击时】可将对方废弃区中的7张卡牌放回到其卡组最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_DELETE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_DELETE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The REAL Lv.5 [Dark Masters]-text Scorpiomon, qualifying the way it actually does — by
    // number, on the shared allowlist. It does NOT carry the trait; the fixture briefly did, which
    // is a printing that does not exist. "[Dark Masters] in its text" is per-card (§4-23-1), so a
    // proxy has to qualify by one of the routes a real card has.
    static SCORPIOMON: CardDef = CardDef {
        number: "BT15-027",
        name: "アノマロカリモン",
        card_type: CardType::Digimon,
        // The real BT15-027 is BLUE (the fixture said purple, which no printing has). Blue matters:
        // it is what makes this card unable to use the printed `Purple Lv.5: Cost 3` line, so a
        // digivolution from it can only have come through the [Dark Masters]-in-text line.
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // `[Special Digivolution Condition] [Digivolve] Lv.5 w/[Dark Masters] in text: Cost 3`.
    //
    // Scorpiomon is BLUE, so the printed `Purple Lv.5: Cost 3` line cannot take it — the only
    // route is the `in_text` line. A colourless Lv.5 line would have taken the red FOE5 too.
    #[test]
    fn the_dark_masters_text_line_takes_a_non_purple_lv5_and_nothing_else() {
        let reg = Registry::new(vec![&CARD, &SCORPIOMON, &FOE5]);
        // A blue Lv.5 whose text names [Dark Masters] digivolves for 3.
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT15-027"], false));
        g.players[0].hand = vec!["BT17-070".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2];
        let before = g.memory;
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["BT15-027", "BT17-070"],
            "the [Dark Masters]-in-text line accepted a BLUE Lv.5"
        );
        assert_eq!(c.memory, before - 3, "cost 3");

        // The control: a RED Lv.5 whose text does not name [Dark Masters] has no line at all.
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-F5"], false));
        g.players[0].hand = vec!["BT17-070".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-F5"], "refused");
        assert_eq!(c.memory, before, "and nothing was paid");
    }

    // [On Play]: place a Lv.5 Dark Masters card from hand → delete an opponent Lv≤5 Digimon.
    #[test]
    fn on_play_places_and_deletes_lv5_or_lower() {
        let reg = Registry::new(vec![&CARD, &SCORPIOMON, &FOE5, &FOE6]);
        let mut g = game();
        g.players[0].hand = vec!["BT17-070".into(), "BT15-027".into()];
        g.players[1].battle.push(inst(10, &["T-F5"], false)); // Lv5 → target
        g.players[1].battle.push(inst(11, &["T-F6"], false)); // Lv6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options
                        .iter()
                        .position(|c| c == "BT15-027")
                        .expect("Scorpiomon offered");
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10) && !options.contains(&11), "only Lv≤5");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let gulf = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT17-070"))
            .expect("ガルフモン");
        assert!(
            gulf.stack().iter().any(|x| x == "BT15-027"),
            "Scorpiomon placed as digivolution card"
        );
        assert!(
            gulf.stack_bottom().map(String::as_str) == Some("BT15-027"),
            "at the BOTTOM"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv5 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv6 survives"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play], but via a real digivolve): place a
    // Lv.5 Dark Masters card from hand → delete an opponent Lv≤5 Digimon.
    #[test]
    fn when_digivolving_places_and_deletes_lv5_or_lower() {
        static SRC5: CardDef = CardDef {
            number: "T-S5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &SCORPIOMON, &FOE5, &FOE6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-S5"], false));
        g.players[0].hand = vec!["BT17-070".into(), "BT15-027".into()];
        g.players[0].deck = vec!["T-S5".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F5"], false)); // Lv5 → target
        g.players[1].battle.push(inst(11, &["T-F6"], false)); // Lv6 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Two digivolve lines (printed Purple Lv.5 + the colourless special Lv.5) both
                // accept the Purple Lv.5 source → a line-choice ChooseMode.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options
                        .iter()
                        .position(|c| c == "BT15-027")
                        .expect("Scorpiomon offered");
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let gulf = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ガルフモン");
        assert!(
            gulf.stack().iter().any(|x| x == "BT15-027"),
            "Scorpiomon placed as digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv5 deleted"
        );
    }

    // [When Attacking]: return 7 from opponent's trash to deck bottom → unsuspend self.
    #[test]
    fn when_attacking_returns_7_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &JUNK, &FOE5]);
        let mut g = game();
        let mut gulf = inst(1, &["BT17-070"], false); // unsuspended so it can declare an attack
        gulf.entered_turn = 0; // not freshly played → may attack
        g.players[0].battle.push(gulf);
        g.players[1].battle.push(inst(10, &["T-JUNK"], false)); // a target to attack
        g.players[1].trash = vec!["T-JUNK".into(); 8];
        g.players[1].trash[0] = "T-F5".into();
        let mut e = Engine::new(g, &reg);
        common::act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices((1..8).collect())],
        );
        let c = e.committed();
        assert_eq!(c.players[1].trash[0], "T-F5");
        // 7 cards returned from opp trash to deck bottom (8 → 1 remaining).
        assert_eq!(
            c.players[1].trash.len(),
            1,
            "7 returned from opponent's trash"
        );
        assert_eq!(
            c.players[1].deck.iter().filter(|x| *x == "T-JUNK").count(),
            7,
            "to deck bottom"
        );
        // Gulfmon ends unsuspended (it suspended to attack, then the effect unsuspended it).
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "Gulfmon unsuspended by its [When Attacking] effect"
        );
    }
}
