//! AD1-007 Siriusmon（シリウスモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Light Dragon].
//! Digivolve: Red Lv.5: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[Gammamon] in text: Cost 3
//! [Effect]
//!   ＜Raid＞ ＜Security A. +1＞ ＜Blocker＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] By placing 3 Digimon cards with
//!     [Gammamon] in their texts from your hand or trash as this Digimon's top or bottom
//!     digivolution cards, delete 1 of your opponent's Digimon with as much or less DP as this
//!     Digimon.
//!   [End of Your Turn] [Once Per Turn] This Digimon with 5 or more digivolution cards may
//!     attack without suspending.
//! [Inherited] / [Security] (none)
//! Q&A:
//!   Q6064/Q6051: "in its text" includes name, traits, effects, inherited effects, rules and
//!     requirement boxes.
//!   Q6065: the "by placing 3" cost cannot be paid with fewer than three cards.
//!
//! References: Q4085, Q4112, Q4998, §15-14-1, §15-7-2, §16-16, §4-3-2, §7-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_007::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_007::EOT_ATTACK_GATE;
use crate::decision::prompt::catalog::ad1_007::MODE_BOTTOM;
use crate::decision::prompt::catalog::ad1_007::MODE_TOP;
use crate::decision::prompt::catalog::ad1_007::PLACE_GATE;
use crate::decision::prompt::catalog::ad1_007::PLACE_PICK;
use crate::decision::prompt::catalog::ad1_007::POS_PICK;

/// "Digimon cards with [Gammamon] in their texts" (Q6064 → the shared Q6051 predicate).
fn gammamon_text_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ad1_007::TEXT_GAMMAMON.matches(&d)
}

/// `[When Digivolving][When Attacking][Once Per Turn]`: BY placing EXACTLY 3 Gammamon-text
/// Digimon cards from hand ∪ trash as this Digimon's top/bottom digivolution cards (Q6065:
/// all-3-or-nothing), delete 1 opponent Digimon with effective DP ≤ this Digimon's (mandatory
/// once the cost is paid).
static PLACE_THREE_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: gammamon_text_digimon,
        count: CostCardCount::Exact(3),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Choose {
            prompt: &POS_PICK,
            top: &MODE_TOP,
            bottom: &MODE_BOTTOM,
        },
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        // Cost paid ⇒ the delete is MANDATORY ("delete 1 …", no second gate). No candidate ⇒ the
        // cost still stands (the placements count toward the [End of Your Turn] box's 5+ gate).
        // Q4085 (RB1-010, same wording): a DP+ inherited effect on a card this effect just placed
        // is already in force, so the threshold is read AFTER the placements.
        let dp = ctx.dp(&me);
        let Some(victim) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(dp), false, &DELETE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
    }),
});

/// `[End of Your Turn][Once Per Turn]`: with 5+ digivolution cards, this Digimon may attack
/// WITHOUT suspending (Q4998 flavour — usable even while already suspended).
fn eot_attack_without_suspending(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // §4-3-2 count (includes face-down digivolution cards).
    if digivolution_card_count(ctx.game, &me) < 5 {
        return Ok(Outcome::Nothing);
    }
    // Pre-filter so the gate is never a dead question: this attack never suspends, so a
    // SUSPENDED attacker is STILL offered (Q4998) — only a genuine "can't attack" bar
    // (summoning sickness without ＜Rush＞, an attack restriction) blocks it (BT12-083 shape).
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    if (inst.played_this_turn() && !ctx.has_keyword(&me, Property::Rush))
        || ctx.restricted(&me, Restriction::Attack)
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&EOT_ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: me,
        suspend: false, // Q4998 family: attack without suspending, usable while suspended
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-007",
    name: "シリウスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Gammamon] in text: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Gammamon),
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Raid,
        Property::SecurityAttack(1),
        Property::Blocker,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By placing 3 Digimon cards with [Gammamon] in their texts from your hand or trash as this Digimon's top or bottom digivolution cards, delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【進化時】【アタック時】[ターンに1回]自分の手札/トラッシュから、「ガンマモン」の記述があるデジモンカード3枚をこのデジモンの進化元の上か下だけに置くことで、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，將3張有記載「伽馬獸」的數碼寶貝卡只放置在此數碼寶貝的進化元上面或下面，並消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]可从我方的手牌/废弃区中，将3张记述有“伽马兽”的数码宝贝卡牌仅置于此数码宝贝的进化源最上方或最下方，并消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] This Digimon with 5 or more digivolution cards may attack without suspending.",
                "【自分のターン終了時】[ターンに1回]進化元が5枚以上あるこのデジモンでレストせずにアタックできる。",
                "【我方回合結束時】［每回合1次］進化元卡有5張以上的此數碼寶貝可以不置為休息狀態進行攻擊。",
                "【我方的回合结束时】[每回合1次]可以不将持有5张或更多进化源的此数码宝贝转换为休息状态而进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PLACE_THREE_THEN_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| eot_attack_without_suspending(ctx),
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // A BLUE Lv.5 with [Gammamon] in its NAME: satisfies ONLY the SDC text line (not the
    // printed Red line) → no line-cost mode pick, deterministically cost 3.
    static GSRC: CardDef = CardDef {
        number: "T-GSRC7",
        name: "Testガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Gammamon-text (by name) placement fodder for the main box.
    static GH1: CardDef = CardDef {
        number: "T-GH17",
        name: "ガンマモンHandA",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GH2: CardDef = CardDef {
        number: "T-GH27",
        name: "ガンマモンHandB",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GT1: CardDef = CardDef {
        number: "T-GT17",
        name: "ガンマモンTrash",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Gammamon-text placement card whose INHERITED effect gives the carrier +1000 DP — the
    // Q4085 shape: the DP+ is in force from the moment it becomes a digivolution card.
    static GH_PLUS: CardDef = CardDef {
        number: "T-GHP7",
        name: "ガンマモンPlusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    static OPP12: CardDef = CardDef {
        number: "T-O127",
        name: "T-O127",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP13: CardDef = CardDef {
        number: "T-O137",
        name: "T-O137",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FIL7",
        name: "T-FIL7",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines() {
        assert_eq!(CARD.play_cost, 12);
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "the printed Red Lv.5 line + the [Gammamon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Gammamon)
                    && r.level == Some(5)
                    && r.cost == 3),
            "the [Gammamon]-in-text SDC half"
        );
        for p in [
            Property::Raid,
            Property::SecurityAttack(1),
            Property::Blocker,
        ] {
            assert!(CARD.properties.contains(&p), "missing {p:?}");
        }
        // The SDC predicate accepts a REAL whitelist member (BT10-011 Canoweissmon, Lv.5 with
        // [Gammamon] in its effect text) and binds the Lv.5 bound onto the text condition.
        assert!(
            crate::cards::card_bt10_011::CARD.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Gammamon)
                    .matches(&crate::cards::card_bt10_011::CARD)
        );
        static G4: CardDef = CardDef {
            number: "T-G47",
            name: "ガンマモンSmall",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static PLAIN5: CardDef = CardDef {
            number: "T-P57",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        assert!(
            !(G4.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Gammamon).matches(&G4)),
            "Lv.4 fails the level bound"
        );
        assert!(
            !(PLAIN5.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Gammamon).matches(&PLAIN5)),
            "no [Gammamon] in text fails"
        );
    }

    // SDC: a real whitelist Lv.5 (BT10-011 Canoweissmon — RED, so it also matches the printed
    // cost-4 line) digivolves into this card; choose the alternate condition and pay cost 3.
    #[test]
    fn sdc_gammamon_text_source_digivolves_at_cost_3() {
        let reg = Registry::new(vec![&CARD, &crate::cards::card_bt10_011::CARD, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT10-011"]));
        g.players[0].hand = vec!["AD1-007".into()];
        g.players[0].deck = vec!["T-FIL7".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    assert_eq!(labels.len(), 2);
                    let text_line = labels
                        .iter()
                        .position(|l| l.en.contains("[Gammamon] in text"))
                        .expect("the in-text line is offered");
                    assert!(labels[text_line].en.ends_with("→ Cost 3"));
                    assert!(
                        labels
                            .iter()
                            .any(|l| l.en.contains("Red") && l.en.ends_with("→ Cost 4"))
                    );
                    e.answer_choice(Answer::Number(text_line as i32))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the SDC line cost 3 was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("AD1-007")
        );
        assert_eq!(c.players[0].hand.len(), 1, "the §8-1-3 digivolve draw");
    }

    // [When Digivolving]: 2 hand + 1 trash Gammamon-text cards placed (all BOTTOM here), then
    // the MANDATORY delete fires — the 12000-DP (equal) opponent dies, the 13000-DP survives.
    #[test]
    fn digivolving_places_three_as_bottom_then_deletes() {
        let reg = Registry::new(vec![&CARD, &GSRC, &GH1, &GH2, &GT1, &OPP12, &OPP13, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-GSRC7"]));
        g.players[0].hand = vec!["AD1-007".into(), "T-GH17".into(), "T-GH27".into()];
        g.players[0].trash = vec!["T-GT17".into()];
        g.players[0].deck = vec!["T-FIL7".into(); 3];
        g.players[1].battle = vec![inst(10, &["T-O127"]), inst(11, &["T-O137"])];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials { min, options, .. } => {
                    gates += 1;
                    assert_eq!(min, 3);
                    assert_eq!(options.len(), 6);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![3, 4, 5]),
                    )
                }
                // The delete pick (single ≤-DP candidate — may auto-resolve).
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Iids(vec![10]),
                ),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(gates, 1, "one complete payment selection");
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert_eq!(
            me.stack(),
            vec![
                "T-GT17".to_string(),
                "T-GH27".to_string(),
                "T-GH17".to_string(),
                "T-GSRC7".to_string(), // the digivolution source
                "AD1-007".to_string(),
            ],
            "3 placements use selection order, top first"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 12000-DP (equal DP qualifies) opponent was deleted — mandatory once paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 13000-DP opponent is above the ≤-DP threshold"
        );
        assert_eq!(
            c.memory,
            10 - 3,
            "the SDC text line cost 3 (blue source — only line)"
        );
    }

    // Q4085 (RB1-010, same wording) — verbatim: 「その進化元効果が…進化元に置かれた時点から
    // DPをプラスする効果を発揮するのであれば、DPがプラスされた数値以下の相手のデジモンを消滅
    // できます」. One of the three placed cards gives +1000, so the threshold is 13000, not 12000,
    // and the 13000-DP opponent dies.
    #[test]
    fn a_placed_card_that_adds_dp_raises_the_threshold_it_is_read_against() {
        let reg = Registry::new(vec![
            &CARD, &GSRC, &GH1, &GH_PLUS, &GT1, &OPP12, &OPP13, &FILL,
        ]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-GSRC7"]));
        g.players[0].hand = vec!["AD1-007".into(), "T-GH17".into(), "T-GHP7".into()];
        g.players[0].trash = vec!["T-GT17".into()];
        g.players[0].deck = vec!["T-FIL7".into(); 3];
        // Only the 13000-DP opponent is on the board: at the printed 12000 it is out of range.
        g.players[1].battle = vec![inst(11, &["T-O137"])];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let selected = constraints
                        .complete_selection(&[], min)
                        .expect("all three cards fit");
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(selected),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(1))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Iids(vec![11]),
                ),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "12000 + the placed card's +1000 reaches the 13000-DP opponent"
        );
    }

    // Q6065: with only 2 candidates across hand ∪ trash the cost can't be paid — the gate is
    // never offered and nothing is placed or deleted.
    #[test]
    fn gate_not_offered_below_three_candidates() {
        let reg = Registry::new(vec![&CARD, &GSRC, &GH1, &GT1, &OPP12, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-GSRC7"]));
        g.players[0].hand = vec!["AD1-007".into(), "T-GH17".into()];
        g.players[0].trash = vec!["T-GT17".into()];
        g.players[0].deck = vec!["T-FIL7".into(); 3];
        g.players[1].battle = vec![inst(10, &["T-O127"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if matches!(kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_gate,
            "2 candidates < 3 ⇒ no cost gate (Q6065 all-3-or-nothing)"
        );
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert_eq!(me.stack().len(), 2, "nothing was placed");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no cost ⇒ no delete"
        );
    }

    // [End of Your Turn]: with 5 digivolution cards the gate is offered; the attack runs
    // WITHOUT suspending (the attacker stays unsuspended) and checks the player's security.
    #[test]
    fn end_of_turn_attacks_without_suspending_with_five_dv_cards() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = game();
        g.memory = 0; // Pass ends p0's turn → the [End of Your Turn] window
        g.players[0].battle.push(inst(
            1,
            &["T-FIL7", "T-FIL7", "T-FIL7", "T-FIL7", "T-FIL7", "AD1-007"],
        ));
        g.players[1].security = vec![SecCard::down("T-FIL7".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                // The EndOfTurnAttack target offer: mode 1 = the first legal target (the player).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(offered, "5 digivolution cards ⇒ the attack gate is offered");
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the end-of-turn attack checked the player's security"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Q4998 family: the attack happened WITHOUT suspending"
        );
    }

    // The 5+ gate: with only 4 digivolution cards the box silently skips (no gate).
    #[test]
    fn end_of_turn_gate_absent_with_four_dv_cards() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = game();
        g.memory = 0;
        g.players[0].battle.push(inst(
            1,
            &["T-FIL7", "T-FIL7", "T-FIL7", "T-FIL7", "AD1-007"],
        ));
        g.players[1].security = vec![SecCard::down("T-FIL7".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(!saw_gate, "4 digivolution cards < 5 ⇒ no attack gate");
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "no attack happened"
        );
    }
}
