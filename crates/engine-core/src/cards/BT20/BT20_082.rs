//! BT20-082 DeathXmon（デクスモン） — Digimon / Purple·Black (DUAL) / Lv.7 / DP 15000 / play cost 15 / Mega /
//!   Virus / [Unanalyzable]·[X Program].
//! Digivolve: Purple Lv.6: Cost 5 (a SINGLE purple line — the only digivolve requirement, despite the
//!   purple·black DUAL identity).
//! [Effect]
//!   ＜Security A. +1＞ ＜Reboot＞ ＜Blocker＞
//!   [All Turns] When this Digimon would leave the battle area by effects, by returning 3 cards with
//!     [Dex] or [DeathX] in their names from your trash to the bottom of the deck, it doesn't leave.
//!   [End of All Turns] [Once Per Turn] Delete all Digimon with the lowest level.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4408 — the [All Turns] "by returning 3 cards" cost can't be paid with only 2; a "by doing X"
//!   condition can't be met by a partial payment (§15-7-3). You must return EXACTLY 3.
//!
//! - DUAL: purple·black identity; the digivolve requirement is the SINGLE printed Purple Lv.6 cost-5
//!   line (no OR-split — there is only one line). The X Program is a digi-type, not a trait gate.
//!
//! References: §15-7.

use crate::card_query::catalog::bt20_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_082::PREVENT_GATE;
use crate::decision::prompt::catalog::bt20_082::PREVENT_PICK;

/// Whether a card's name contains [Dex] or [DeathX] (§2-3-1-3 contains, alias-aware).
fn dex_or_deathx(def: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_1.matches(&def)
}

/// `[All Turns]` self-leave PREVENT: when THIS Digimon would leave by an effect, by returning 3
/// [Dex]/[DeathX] cards from the trash to the deck bottom, it doesn't leave.
static LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave {
            iid,
            by_player,
            battle,
            ..
        } = ctx.event.clone()
        else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // the leaver must be THIS Digimon
        }
        // "by effects" — only an effect-caused leave (a §14 battle / §17 rule leave has `by_player == None`).
        if battle || by_player.is_none() {
            return false;
        }
        // §15-7-3 cost: return EXACTLY 3 [Dex]/[DeathX] cards from the trash (Q4408 — fewer than 3 in the
        // trash ⇒ unpayable ⇒ the offer is skipped).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: dex_or_deathx,
            count: CostCardCount::Exact(3),
            position: CostPlacementPosition::Bottom,
            prompt: &PREVENT_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// `[End of All Turns][OPT]`: delete ALL Digimon (both players) with the lowest level.
fn delete_all_lowest_level(ctx: &Ctx) -> RunResult {
    let all = ctx.all_digimons(Filter::any_digimon());
    let lowest = CardNumber::lowest(all.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));

    if !lowest.exists() {
        return Ok(Outcome::Nothing); // no Digimon with a printed level → nothing to delete
    };
    let ops = Simultaneous::Delete {
        targets: all
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
                    == lowest
            })
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT20-082",
    name: "デクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(6),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNANALYZABLE, crate::TypeTrait::X_PROGRAM],
    properties: &[
        Property::SecurityAttack(1),
        Property::Reboot,
        Property::Blocker,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of All Turns] [Once Per Turn]",
                "【お互いのターン終了時】[ターンに1回]",
                "【雙方回合結束時】［每回合1次］",
                "【双方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of All Turns] [Once Per Turn] Delete all Digimon with the lowest level.",
                "【お互いのターン終了時】[ターンに1回]最もLv.の低いデジモン全てを消滅させる。",
                "【雙方回合結束時】［每回合1次］消滅全數Lv.最低的數碼寶貝。",
                "【双方的回合结束时】[每回合1次]消灭所有Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area by effects, by returning 3 cards with [Dex] or [DeathX] in their names from your trash to the bottom of the deck, it doesn't leave.",
                "【お互いのターン】このデジモンが効果でバトルエリアを離れるとき、自分のトラッシュから、名称に「デクス」を含むカード3枚をデッキの下に戻すことで、離れない。",
                "【雙方回合】此數碼寶貝因效果即將離開戰鬥區時，從我方廢卡區中，將3張名稱包含「死X(死亡)」的卡片放回卡組下面，即不會離開。",
                "【双方的回合】当此数码宝贝因效果将要离开战斗区时，可从我方的废弃区中，将3张名称中包含“死X”的卡牌放回到卡组最下方，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_all_lowest_level(ctx),
        };
        &[
            Effect::staged(
                When::WouldLeave,
                StagedEffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &LEAVE_PREVENT_STAGES,
                },
            ),
            // [End of All Turns][OPT] = the EndOfTurn + EndOfOpponentTurn pair, each [Once Per Turn].
            BOX_0.at(When::EndOfTurn),
            BOX_0.at(When::EndOfOpponentTurn),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC6: CardDef = CardDef {
        number: "T-SRC6",
        name: "Src6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static DEX_A: CardDef = CardDef {
        number: "T-DEXA",
        name: "デクスドルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DEATHX_B: CardDef = CardDef {
        number: "T-DXB",
        name: "デクスDorugamon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LV3: CardDef = CardDef {
        number: "T-L3",
        name: "OppL3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV6: CardDef = CardDef {
        number: "T-L6",
        name: "OppL6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_single_digivolve_line() {
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.digivolve.len(), 1, "a single purple Lv.6 line");
        assert_eq!(CARD.digivolve[0].colors, [Color::Purple]);
    }

    // [All Turns]: an effect bounce of DeathXmon is prevented by returning 3 [Dex]/[DeathX] cards from
    // the trash to the deck bottom. REVERT-PROOF: with only 2 such cards the prevent isn't offered.
    #[test]
    fn effect_leave_prevented_by_returning_three() {
        // A p1 Option that returns p0's iid 1 (DeathXmon) to hand — an effect-caused leave.
        static BOUNCE: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncer",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC6, &DEX_A, &DEATHX_B, &BOUNCE]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        // Memory on p1's (the turn player's) side so the UseOption doesn't end p1's turn — otherwise
        // turn-end fires DeathXmon's own [End of Opponent Turn] delete-all-lowest, which (it being the
        // only Digimon on the board) deletes DeathXmon itself and masks the bounce-prevent under test.
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-082"])); // DeathXmon
        g.players[0].trash = vec!["T-DEXA".into(), "T-DXB".into(), "T-DEXA".into()]; // 3 [Dex]/[DeathX]
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..3.min(options.len())).collect()),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the bounce was prevented"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| reg
                    .get(x)
                    .is_some_and(|d| dex_or_deathx(LiveCard::loose(d))))
                .count(),
            0,
            "all 3 [Dex]/[DeathX] cards left the trash (returned to deck bottom)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "the 3 cards went to the deck bottom"
        );
    }

    // [All Turns]: with only 2 [Dex]/[DeathX] cards the cost is unpayable (Q4408) → no prevent offered →
    // the bounce goes through (revert-proof for the `< 3` guard).
    #[test]
    fn cannot_pay_with_two_cards() {
        static BOUNCE: CardDef = CardDef {
            number: "T-BNC",
            name: "Bouncer",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEX_A, &BOUNCE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        // Memory on p1's (turn player's) side so the UseOption doesn't end p1's turn — otherwise
        // DeathXmon's [End of Opponent Turn] delete-all-lowest would delete DeathXmon itself and the
        // "iid 1 left battle" assertion would pass for the WRONG reason (not the unpayable < 3 guard).
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-082"]));
        g.players[0].trash = vec!["T-DEXA".into(), "T-DEXA".into()]; // only 2 → can't pay
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the bounce went through (unpayable)"
        );
    }

    // [End of All Turns][OPT]: at the controller's turn end, delete ALL Digimon (both players) with the
    // lowest level (the Lv.3 dies; the Lv.6 / Lv.7 survive).
    #[test]
    fn end_of_turn_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP_LV3, &OPP_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC6", "BT20-082"])); // DeathXmon (Lv.7) over a Lv.6 dvc
        g.players[1].battle.push(inst(10, &["T-L3"])); // Lv.3 → lowest, deleted
        g.players[1].battle.push(inst(11, &["T-L6"])); // Lv.6 → survives
        let mut e = Engine::new(g, &reg);
        // Pass → ends the turn (§6-5-1); the [End of Your Turn] half fires for the turn player (p0).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 (lowest) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survives"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "DeathXmon (Lv.7, not the lowest) survives"
        );
    }

    // box #2 [End of Opponent's Turn][OPT]: when the OPPONENT's turn ends, delete ALL Digimon (both
    // players) with the lowest level.
    #[test]
    fn end_of_opponent_turn_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP_LV3, &OPP_LV6]);
        let mut g = Game::new();
        g.turn = 1; // p1 (the opponent, from DeathXmon's owner p0's perspective) is active
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3; // memory on p1's (the turn player's) side — the turn hasn't already ended
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC6", "BT20-082"])); // DeathXmon (Lv.7) over a Lv.6 dvc
        g.players[1].battle.push(inst(10, &["T-L3"])); // Lv.3 → lowest, deleted
        g.players[1].battle.push(inst(11, &["T-L6"])); // Lv.6 → survives
        let mut e = Engine::new(g, &reg);
        // Pass → ends p1's turn (§6-5-1); the [End of Opponent's Turn] half fires for p0's DeathXmon.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 (lowest) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survives"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "DeathXmon (Lv.7, not the lowest) survives"
        );
    }
}
