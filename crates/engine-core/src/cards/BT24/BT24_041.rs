//! BT24-041 Minervamon（ミネルヴァモン） — Digimon / Yellow·Black / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Yellow·Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Beastkin]/[Dark Dragon]/[TS] trait: Cost 3
//!   (trait OR = THREE separate lines).
//! [Effect]
//!   When this card would be played, if you have an [Iliad] trait Digimon or Tamer, reduce the
//!     play cost by 5.
//!   [On Play] [When Digivolving] [On Deletion] You may play 1 play cost 5 or lower [Iliad] trait
//!     card from your hand without paying the cost. Then, to 1 of your opponent's Digimon,
//!     ＜De-Digivolve 1＞ for each of your Digimon.
//!   [Opponent's Turn] All of your [Iliad] trait Digimon gain ＜Reboot＞ and ＜Blocker＞.
//! [Inherited] (none)
//! Q&A: Q5627 — the ＜De-Digivolve＞ half happens even when no card is played. Q5628 — "for each
//!   of your Digimon" = N INDEPENDENT ＜De-Digivolve 1＞ activations (never one ＜De-Digivolve N＞;
//!   a top that turns effect-immune mid-sequence stops the later ones — the per-op immunity check).
//!   Q5629 — the played Digimon is on the field for the "then" half and DP→0 deletions wait for
//!   the post-effect §17 rule check.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_041::DEDIGI_PICK;

/// "1 play cost 5 or lower [Iliad] trait card" — a §7-1 playable card (Digimon/Tamer; an Option
/// is used, never played) with the [Iliad] trait and printed play cost ≤ 5.
fn iliad_le5(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && d.is_play_cost_at_most(5)
        && crate::card_query::catalog::bt24_041::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]/[When Digivolving]/[On Deletion]`: the optional free play, then N independent
/// ＜De-Digivolve 1＞ on 1 opponent Digimon (N = each of your Digimon, Q5627/Q5628/Q5629).
fn play_then_dedigivolve(ctx: &Ctx) -> RunResult {
    let play = common::pick_free_play_from_zones_step(ctx, &[Zone::Hand], iliad_le5)?;
    let next = |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        // Q5627: the ＜De-Digivolve＞ half happens whether or not a card was played.
        let n = ctx.all_digimons(Filter::your_digimon()).len();
        if n > 0
            && let Some(t) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
        {
            // Q5628: N INDEPENDENT ＜De-Digivolve 1＞ ops — never a single count-N op.
            for _ in 0..n {
                ops.push(Op::DeDigivolve {
                    iid: t.clone(),
                    max: 1,
                });
            }
        }
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    };
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], move |ctx, _| next(ctx))),
        None => next(ctx),
    }
}

/// Would-be-played: -5 while you have a field [Iliad] Digimon or Tamer.
fn iliad_discount(pctx: &PersistentCtx) -> i32 {
    let has = controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        (d.is_digimon() || d.is_tamer())
            && crate::card_query::catalog::bt24_041::TRAIT_EXACT_1.matches(&d)
    });
    if has { 5 } else { 0 }
}

/// `[Opponent's Turn]` recipients: your [Iliad] trait Digimon (Minervamon itself included).
fn iliad_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt24_041::TRAIT_EXACT_1.matches(&d)
}
pub static CARD: CardDef = CardDef {
    number: "BT24-041",
    name: "ミネルヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Beastkin]/[Dark Dragon]/[TS]: trait OR = 3 lines.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["獣人型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["魔竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    play_cost_mods: &[PlayCostMod {
        reduction: iliad_discount,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1, 2],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving] [On Deletion]",
            "【登場時】【進化時】【消滅時】",
            "【登場時】【進化時】【消滅時】",
            "【登场时】【进化时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] [On Deletion] You may play 1 play cost 5 or lower [Iliad] trait card from your hand without paying the cost. Then, to 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for each of your Digimon.",
            "【登場時】【進化時】【消滅時】自分の手札から、特徴に「イリアス」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。その後、相手のデジモン1体を自分のデジモン1体ごとに、≪退化1≫。",
            "【登場時】【進化時】【消滅時】從我方手牌中，1張擁有「伊利亞斯」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。之後，我方每有1隻數碼寶貝，將對方1隻數碼寶貝《退化1》。",
            "【登场时】【进化时】【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“伊利亚斯”特征且登场费用不高于5的卡牌。此后，选择对方的1只数码宝贝，我方的场上每存在1只数码宝贝，将被选中的数码宝贝《退化1》。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_then_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_then_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_then_dedigivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(iliad_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Reboot),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ILIAD_MON: CardDef = CardDef {
        number: "T-IL4",
        name: "Iliad4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static ILIAD_TAMER: CardDef = CardDef {
        number: "T-ILT",
        name: "IliadTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static OPP_L3: CardDef = CardDef {
        number: "T-L3",
        name: "L3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_L4: CardDef = CardDef {
        number: "T-L4",
        name: "L4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-L5",
        name: "L5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_L6: CardDef = CardDef {
        number: "T-L6",
        name: "L6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Yellow Lv.5 digivolve target for the printed line (cost 4).
    static HOST5Y: CardDef = CardDef {
        number: "T-H5Y",
        name: "Host5ymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // Deletes the fixed iid 1 (the [On Deletion] driver — same colour as Minervamon so
    // the §4-22 colour requirement is met while it's still on the field).
    static DELETER1: CardDef = CardDef {
        number: "T-DEL1",
        name: "Deleter1",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert_eq!(CARD.digivolve.len(), 5, "2 colour lines + 3 trait OR lines");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["獣人型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["魔竜型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 3)
        );
    }

    // With a field [Iliad] Digimon the play costs 12 - 5 = 7; the [On Play] plays an [Iliad]
    // Digimon from hand free, then ＜De-Digivolve 1＞ × 3 (Iliad4mon + Minervamon + the played
    // Digimon, Q5628/Q5629).
    #[test]
    fn discounted_play_then_triple_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &ILIAD_MON, &OPP_L3, &OPP_L4, &OPP_L5, &OPP_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-IL4"])); // the discount + count source
        g.players[0].hand = vec!["BT24-041".into(), "T-IL4".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-L3", "T-L4", "T-L5", "T-L6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if e.decision().expect("d").prompt.label.as_ref() == Some(&DEDIGI_PICK) {
                assert_eq!(e.game().players[0].battle.len(), 3);
                assert!(e.game().players[0].hand.is_empty());
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 8 - 7, "played for 12 - 5 = 7 (field [Iliad])");
        assert!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-IL4"))
                .count()
                >= 2,
            "the hand [Iliad] Digimon was played for free"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-L3".to_string()],
            "3 × ＜De-Digivolve 1＞ (Iliad4mon + Minervamon + the played Digimon)"
        );
    }

    // Q5627: declining the play still ＜De-Digivolve＞s (1 × — Minervamon is the only Digimon).
    #[test]
    fn q5627_dedigivolves_even_without_playing() {
        let reg = Registry::new(vec![&CARD, &ILIAD_TAMER, &OPP_L4, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-041".into(), "T-ILT".into()];
        g.players[1].battle.push(inst(20, &["T-L4", "T-L5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline the play
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 12, "no field [Iliad] → the full cost 12");
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-L4".to_string()],
            "1 × ＜De-Digivolve 1＞ even though no card was played (Q5627)"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-ILT"),
            "the declined card stays in hand"
        );
    }

    // [Opponent's Turn]: your [Iliad] Digimon gain ＜Reboot＞ and ＜Blocker＞ — only on the
    // opponent's turn.
    #[test]
    fn opponent_turn_grants_reboot_and_blocker() {
        let reg = Registry::new(vec![&CARD, &ILIAD_MON]);
        let mut g = Game::new();
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-041"]));
        g.players[0].battle.push(inst(2, &["T-IL4"]));
        g.turn = 1; // the opponent's turn (relative to p0)
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Reboot));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Blocker));
        g.turn = 0; // your own turn — the grant is off
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Reboot));
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Blocker));
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Minervamon plays a hand [Iliad] Digimon free, then ＜De-Digivolve 1＞ per your Digimon.
    #[test]
    fn when_digivolving_plays_then_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &HOST5Y, &ILIAD_MON, &OPP_L3, &OPP_L4, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-H5Y"]));
        g.players[0].hand = vec!["BT24-041".into(), "T-IL4".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-L3", "T-L4", "T-L5"]));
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "2 × ＜De-Digivolve 1＞ (Minervamon + the played Digimon)"
        );
    }

    // Box coverage: [On Deletion] (effect[2], same body) — deleting Minervamon still
    // plays the free [Iliad] Digimon and ＜De-Digivolve 1＞s once (the played Digimon; Minervamon
    // itself has already left the field by the time this runs).
    #[test]
    fn on_deletion_plays_then_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &ILIAD_MON, &OPP_L4, &OPP_L5, &DELETER1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-041"]));
        g.players[0].hand = vec!["T-DEL1".into(), "T-IL4".into()];
        g.players[1].battle.push(inst(20, &["T-L4", "T-L5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Minervamon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IL4")),
            "the free [Iliad] play still happened"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack().len(),
            1,
            "1 × ＜De-Digivolve 1＞ (the played Digimon — Minervamon already left)"
        );
    }
}
