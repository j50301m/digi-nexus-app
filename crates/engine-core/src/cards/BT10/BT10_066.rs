//! BT10-066 DarkKnightmon（ダークナイトモン） — Black Digimon, Lv.5, DP 7000, play cost 8, Ultimate, Virus,
//! [Dark Knight]/[Twilight].
//! Digivolve: Black Lv.4: cost 4.
//! Effect: [On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if DigiXrosing with 2
//!         cards, delete 1 of your opponent's Digimon with a play cost of 5 or less.
//!         [All Turns] When this Digimon would be deleted, by returning 1 level 4 or lower black
//!         Digimon card from this Digimon's digivolution cards to its owner's hand, you may play 1
//!         [SkullKnightmon] or [DeadlyAxemon] from this Digimon's digivolution cards without paying
//!         its play cost.
//! Special Play Condition: DigiXros -2: [SkullKnightmon] × [DeadlyAxemon].
//! Inherited: (none)
//! Security: (none)
//!
//! Boxes:
//!
//! - DigiXros -2: [SkullKnightmon] × [DeadlyAxemon] (two name slots, cost reduction 2).
//!
//! References: Q1989, §15-7.

use crate::card_query::catalog::bt10_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_066::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt10_066::DELETE_PICK;
use crate::decision::prompt::catalog::bt10_066::PLAY_CARD_PICK;
use crate::decision::prompt::catalog::bt10_066::RETURN_CARD_PICK;
use crate::decision::prompt::catalog::bt10_066::RETURN_GATE;

fn lv4_or_lower_black_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Black)
        && d.printed_level().matches(|l| l <= 4)
}

fn skull_or_deadly(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_SKULLKNIGHTMON.matches(&d) || query::NAME_EXACT_DEADLYAXEMON.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return xros_delete(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid, max: 1 }],
        |ctx, _| xros_delete(ctx),
    ))
}

fn xros_delete(ctx: &Ctx) -> RunResult {
    if ctx.event.digixros_material_count() != Some(2) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

/// M2 custom `WouldBeDeletedSelf`: by returning 1 Lv≤4 black Digimon under-card to hand, you may play
/// 1 [SkullKnightmon]/[DeadlyAxemon] under-card free. Non-preventing (the deletion still proceeds).
static WOULD_BE_DELETED_SELF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| lv4_or_lower_black_digimon(d),
        prompt: &RETURN_CARD_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // Q1989: the benefit is optional and may find nothing. The stack is read after the
        // return, so what is left carries its own current indices.
        let Some(inst) = ctx.game.instance(&me) else {
            return Ok(Outcome::Nothing);
        };
        let play_cands: Vec<(usize, CardId)> = inst
            .under_cards_with_ids(ctx.registry)
            .filter(|(_, _source_id, d)| skull_or_deadly(*d))
            .map(|(i, source_id, _d)| (i, source_id.to_string()))
            .collect();
        if play_cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let locations: Vec<_> = play_cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (0, 1), &PLAY_CARD_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT10-066",
    name: "ダークナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_KNIGHT, crate::TypeTrait::TWILIGHT],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スカルナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["デッドリーアックスモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, if DigiXrosing with 2 cards, delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【登場時】相手のデジモン1体を≪退化1≫し、その後、2枚デジクロスしていたとき、登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【登場時】將對方1隻數碼寶貝《退化1》，之後，2張卡片進行數碼合體時，消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【登场时】将对方的1只数码宝贝《退化1》，此后，当进行了2张卡牌的数码合体时，消灭对方1只登场费用不高于5的数码宝贝。",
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
                "[All Turns] When this Digimon would be deleted, by returning 1 level 4 or lower black Digimon card from this Digimon's digivolution cards to its owner's hand, you may play 1 [SkullKnightmon] or [DeadlyAxemon] from this Digimon's digivolution cards without paying its play cost.",
                "【お互いのターン】このデジモンが消滅するとき、このデジモンの進化元の黒のLv.4以下のデジモンカード1枚を手札に戻すことで、このデジモンの進化元から、「スカルナイトモン」か「デッドリーアックスモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝將消滅時，將1張此數碼寶貝的進化元中的黑色Lv.4以下數碼寶貝卡放回手牌，並從此數碼寶貝的進化元中，1張「骷髏騎士獸」或「致命巨斧獸」不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要被消灭时，可将此数码宝贝进化源中1张等级不高于Lv.4的黑色数码宝贝卡牌放回到手牌中，并可以从此数码宝贝的进化源中不支付费用登场1张“骷髅骑士兽”或“致命巨斧兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeDeletedSelf,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_DELETED_SELF_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SKULL: CardDef = CardDef {
        number: "T-SKULL",
        name: "スカルナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLACK3: CardDef = CardDef {
        number: "T-BLK3",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5), // ≤5 → deletable
        ..CardDef::EMPTY
    };
    static OPPDIGI: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The second DigiXros material — a [DeadlyAxemon].
    static DEADLY: CardDef = CardDef {
        number: "T-DEADLY",
        name: "デッドリーアックスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn the_newly_cheap_dedigivolved_target_is_offered_for_deletion() {
        static EXPENSIVE: CardDef = CardDef {
            number: "T-EXPENSIVE",
            name: "Expensive",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SKULL, &DEADLY, &OPPDIGI, &EXPENSIVE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT10-066".into(), "T-SKULL".into(), "T-DEADLY".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPD", "T-EXPENSIVE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![
                    crate::XrosMaterialData::Hand(1),
                    crate::XrosMaterialData::Hand(2)
                ],
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().players[1].battle[0].stack(), &["T-OPPD"]);
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { options, .. } if options == &[10]));
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(
            e.committed().players[1].trash,
            vec!["T-EXPENSIVE", "T-OPPD"]
        );
        assert_eq!(e.committed().memory, 6);
    }

    // [On Play] driven by a REAL DigiXros-2 (SkullKnightmon × DeadlyAxemon): playing DarkKnightmon via
    // DigiXros records its 2 actual materials → its [On Play] uses that receipt, so it
    // ＜De-Digivolve 1＞s an opp Digimon AND deletes an opp Digimon with cost ≤5. Drives the full box.
    #[test]
    fn on_play_digixros2_dedigivolves_and_deletes() {
        let reg = Registry::new(vec![&CARD, &SKULL, &DEADLY, &OPP5, &OPPDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // DarkKnightmon in hand; the two DigiXros materials in hand.
        g.players[0].hand = vec!["BT10-066".into(), "T-SKULL".into(), "T-DEADLY".into()];
        // Opp targets: one WITH a digivolution card (the de-digivolve target) and one cost-5 (delete).
        g.players[1].battle.push(inst(10, &["T-OPPD", "T-OPP5"])); // de-digi target (2-card stack)
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // delete target (play cost 5)
        let mut e = Engine::new(g, &reg);
        // DigiXros-2: place SkullKnightmon (hand idx 1) + DeadlyAxemon (hand idx 2) under DarkKnightmon.
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ],
        });
        let mut guard = 0;
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The boxes ask in order: 1st ChooseDigimon = the ＜De-Digivolve＞ target (iid 10, the
                // 2-card stack), 2nd = the cost-≤5 delete target (iid 11). Dispatch by pick ORDER (both
                // iids are valid candidates for each step, so iid-matching alone is ambiguous).
                DecisionKind::ChooseDigimon { .. } => {
                    let want = if digimon_picks == 0 {
                        10
                    } else {
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .unwrap()
                                .stack(),
                            &["T-OPPD"]
                        );
                        11
                    };
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![want]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // DarkKnightmon is on the field over its 2 DigiXros materials.
        let dk = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-066"))
            .expect("DarkKnightmon played via DigiXros");
        assert_eq!(
            dk.stack().len(),
            3,
            "DarkKnightmon over its 2 DigiXros materials"
        );
        // ＜De-Digivolve 1＞ trimmed iid 10's top (2-card stack → 1).
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the de-digivolve target lost its top card"
        );
        // The cost-5 opp Digimon (iid 11) was DELETED (gated on the actual two-material receipt).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 opp Digimon was deleted (DigiXros-2 gate met)"
        );
    }

    // [All Turns] M2: when deleted, return a Lv≤4 black under-card → play a [SkullKnightmon]
    // under-card free; DarkKnightmon is still deleted.
    #[test]
    fn would_be_deleted_returns_under_and_plays_skull() {
        let reg = Registry::new(vec![&CARD, &SKULL, &BLACK3, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can ActivateMain the deleter
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 50;
        // Stack bottom→top: SkullKnightmon (a [SkullKnightmon] under-card, Lv4 black),
        // Blackmon (a Lv3 black under-card = the return cost), DarkKnightmon (top).
        g.players[0]
            .battle
            .push(inst(1, &["T-SKULL", "T-BLK3", "BT10-066"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Two ChooseCards decisions: the RETURN-cost pick offers both under-cards
                // (T-SKULL + T-BLK3) — choose the Lv3 black Blackmon as the cost so the
                // [SkullKnightmon] survives to be the free play; the PLAY pick offers only
                // T-SKULL. Match on the offered options to answer each correctly.
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-BLK3").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // DarkKnightmon was deleted (the window never prevents the leave).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "DarkKnightmon is still deleted"
        );
        // A Blackmon (Lv3 black) returned to hand (the cost).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BLK3"),
            "the Lv≤4 black under-card returned to hand"
        );
        // SkullKnightmon was played to the field free (a fresh battle instance).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SKULL")),
            "[SkullKnightmon] was played from the digivolution cards for free"
        );
    }
}
