//! BT18-079 Velgrmon（ベルグモン） — Digimon / Purple / Lv.4 / DP 7000 / play cost 7 / Hybrid / Variable /
//!   [Giant Bird].
//! Digivolve: Purple Lv.3: Cost 4. (Also the spirit / named lines below.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Koichi Kimura]: Cost 3/[Duskmon]: Cost 1
//!         [On Play] [When Digivolving] For each color your opponent's Digimon and Tamers have, trash 1
//!           card from the tops of both players' decks. Then, for each card this effect trashed, this
//!           Digimon gets +1000 DP for the turn.
//!         [End of Attack] By deleting 1 level 4 or lower purple Digimon, delete all of your opponent's
//!           Digimon with the lowest level.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!           battled.)
//! Security: (none)
//! Q&A: Q3037 — count the DISTINCT colours across the opponent's Digimon AND Tamers (1 red&blue Digimon
//!      + 1 red&yellow Tamer = 3 colours → trash 3 from EACH deck). Q3034-3036/Q6659-6661 — spirit
//!      semantics (the [Koichi Kimura] Tamer is NOT a digivolving Digimon; bonus draw happens; a Digimon
//!      digivolving from a Tamer played this turn can't attack this turn; a Tamer under-card confers its
//!      inherited effects).
//!
//! Q&A references: Q2913.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_079::COST_GATE;
use crate::decision::prompt::catalog::bt18_079::COST_PICK;

/// Distinct effective colours across the opponent's field Digimon AND Tamers (Q3037).
fn distinct_opp_board_colors(ctx: &Ctx) -> usize {
    let opp = 1 - ctx.controller;
    let mut colors: Vec<Color> = Vec::new();
    for inst in ctx.game.battle(opp) {
        let is_dgm_or_tamer = top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() || d.is_tamer());
        if !is_dgm_or_tamer {
            continue;
        }
        for col in ctx.game.effective_colors(ctx.registry, &inst.iid()) {
            if !colors.contains(&col) {
                colors.push(col);
            }
        }
    }
    colors.len()
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let n = distinct_opp_board_colors(ctx);
    if n == 0 {
        return Ok(Outcome::Nothing); // no opponent board colours → nothing trashed
    }
    let me = match ctx.self_iid.clone() {
        Some(m) => m,
        None => return Ok(Outcome::Nothing),
    };
    // "trash N from the tops of BOTH players' decks", then "for each card THIS EFFECT TRASHED,
    // +1000 DP for the turn" — the number comes from what the two mills reported, never from the
    // deck sizes they were aimed at.
    let opp = 1 - ctx.controller;
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashTopDeck {
                player: ctx.controller,
                n: n as u8,
            },
            Op::TrashTopDeck {
                player: opp,
                n: n as u8,
            },
        ],
        move |_ctx, applied| {
            let trashed = applied.count(0) + applied.count(1);
            Ok(if trashed == 0 {
                Outcome::Nothing
            } else {
                Outcome::Sequence(vec![Op::ModifyDp {
                    iid: me,
                    delta: 1000 * trashed as i32,
                    duration: Duration::ThisTurn,
                }])
            })
        },
    ))
}

/// `[End of Attack]`: by deleting 1 Lv≤4 purple Digimon (any player's), delete ALL opponent Digimon at
/// the lowest level.
const END_OF_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // The §15-7 cost candidates: any Lv≤4 purple field Digimon.
            let cost_cands: Vec<Iid> = ctx
                .all_digimons(Filter::any_digimon().max_level(4))
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .effective_colors(ctx.registry, iid)
                        .contains(&Color::Purple)
                })
                .collect();
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "delete all of your opponent's Digimon with the lowest level" — min printed level on
        // the post-cost board, delete every opponent Digimon at it (BT9-031 idiom; a card with
        // no printed level is excluded from the extreme).
        let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
        let lowest = CardNumber::lowest(opp_digimon.iter().map(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
        }));
        if !lowest.exists() {
            return Ok(Outcome::Nothing);
        }
        let ops = Simultaneous::Delete {
            targets: opp_digimon
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid)
                        .map_or(CardNumber::ABSENT, |d| d.effective_level())
                        == lowest
                })
                .collect(),
        }
        .into_ops();
        Ok(Outcome::Sequence(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT18-079",
    name: "ベルグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Purple Lv.3: Cost 4" (mono-purple — no OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Duskmon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ダスクモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    attribute: Attribute::Variable,
    // Named spirit line: [Koichi Kimura]: Cost 3 (onto the named Tamer, treated as a Lv.3 Digimon).
    digivolve_onto_tamer: &[
        SpiritEvolution {
            names: &["木村輝一"],
            cost: SpiritCost::Memory(3),
            ..SpiritEvolution::EMPTY
        },
        SpiritEvolution {
            color: Some(Color::Purple),
            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        },
    ],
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
                "[On Play] [When Digivolving] For each color your opponent's Digimon and Tamers have, trash 1 card from the tops of both players' decks. Then, for each card this effect trashed, this Digimon gets +1000 DP for the turn.",
                "【登場時】【進化時】相手のデジモン/テイマーの色1色ごとに、お互いのデッキを上から1枚破棄する。その後、この効果で破棄した1枚ごとに、ターン終了まで、このデジモンをDP+1000。",
                "【登場時】【進化時】對方的數碼寶貝/馴獸師每有1種顏色，從雙方卡組最上面廢除1張卡片。之後，以此效果每廢除1張卡片，在回合結束前，此數碼寶貝的DP值+1000。",
                "【登场时】【进化时】对方的数码宝贝/驯兽师每有1种颜色，丢弃双方卡组最上方的1张卡牌。此后，通过此效果每丢弃1张卡牌，直到回合结束为止，此数码宝贝的DP+1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] By deleting 1 level 4 or lower purple Digimon, delete all of your opponent's Digimon with the lowest level.",
                "【アタック終了時】紫のLv.4以下のデジモン1体を消滅させることで、最もLv.の低い相手のデジモン全てを消滅させる。",
                "【攻擊結束時】消滅1隻紫色Lv.4以下的數碼寶貝，消滅對方全數Lv.最低的數碼寶貝。",
                "【攻击结束时】可消灭1只等级不高于Lv.4的紫色数码宝贝，并消灭对方所有Lv.数值最低的数码宝贝。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_ATTACK_STAGES,
            },
        ),
    ],
    // Inherited ＜Retaliation＞ — role-scoped grant (only a carrier gains it, never Velgrmon's own top).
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

    // An opponent Digimon coloured Red+Blue (2 distinct colours).
    static OPP_RB: CardDef = CardDef {
        number: "T-RB",
        name: "RedBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Tamer coloured Yellow (adds 1 new colour).
    static OPP_YT: CardDef = CardDef {
        number: "T-YT",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 purple source for digivolving into Velgrmon (the printed cost-4 line).
    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Digimon of two levels — to test "delete all lowest level".
    static OPP_LV3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: 3 distinct opp colours → trash 3 from each deck, +1000×6 DP.
    #[test]
    fn digivolving_trashes_per_color_and_buffs_self() {
        let reg = Registry::new(vec![&CARD, &OPP_RB, &OPP_YT, &PURPLE4, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"])); // a Lv.3 purple source
        g.players[0].hand = vec!["BT18-079".into()];
        // Both decks deep enough (the §8-1-3 draw + the 3-per-deck trash).
        g.players[0].deck = vec!["T-JUNK".into(); 6];
        g.players[1].deck = vec!["T-JUNK".into(); 6];
        g.players[1].battle.push(inst(10, &["T-RB"])); // red+blue Digimon
        g.players[1].battle.push(inst(11, &["T-YT"])); // yellow Tamer → 3 distinct colours total
        let my_deck_before = g.players[0].deck.len();
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // §8-1-3 draws 1 from my deck FIRST, then 3 trashed → my deck dropped by 4.
        assert_eq!(
            c.players[0].deck.len(),
            my_deck_before - 4,
            "my deck: 1 draw + 3 trashed"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before - 3,
            "opponent deck: 3 trashed"
        );
        // 6 cards trashed total → +6000 DP this turn → Velgrmon (7000) at 13000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000 + 6000,
            "+1000 per trashed card"
        );
    }

    // The DP rider counts what the mills REPORTED, not the deck sizes they were aimed at: hand the
    // continuation a batch where only 1 of the 3+3 cards moved and the buff is +1000, not +6000.
    #[test]
    fn the_dp_rider_counts_the_cards_the_mills_reported() {
        let reg = Registry::new(vec![&CARD, &OPP_RB, &OPP_YT, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-079"]));
        g.players[0].deck = vec!["T-JUNK".into(); 6];
        g.players[1].deck = vec!["T-JUNK".into(); 6];
        g.players[1].battle.push(inst(10, &["T-RB"])); // red+blue
        g.players[1].battle.push(inst(11, &["T-YT"])); // +yellow → 3 distinct colours
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT18-079".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_or_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-buff shape");
        };
        assert!(
            matches!(
                ops.as_slice(),
                [
                    crate::OpData::TrashTopDeck { player: 0, n: 3 },
                    crate::OpData::TrashTopDeck { player: 1, n: 3 }
                ]
            ),
            "step 1 is the two mills alone, got {ops:?}"
        );
        let outcome = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![
                crate::OpReportData::counted(CountSubject::Cards, 1, false),
                crate::OpReportData::counted(CountSubject::Cards, 0, false),
            ]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Sequence(ref o) if matches!(&(o.as_slice()), [crate::OpData::ModifyDp { iid: expected_instance_0, delta: 1000, .. }] if expected_instance_0.eq(&ctx.game.test_reference(1)))),
            "1 card really trashed ⇒ +1000, got {outcome:?}"
        );
        // Nothing trashed at all ⇒ no buff op.
        let crate::OutcomeData::ThenSequence { then, .. } =
            on_play_or_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step shape");
        };
        assert!(matches!(
            then(
                &ctx,
                &crate::AppliedData::test_from_reports(vec![
                    crate::OpReportData::counted(CountSubject::Cards, 0, false),
                    crate::OpReportData::counted(CountSubject::Cards, 0, false),
                ]),
            )
            .expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_trashes_per_color_and_buffs_self() {
        let reg = Registry::new(vec![&CARD, &OPP_RB, &OPP_YT, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-079".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 6];
        g.players[1].deck = vec!["T-JUNK".into(); 6];
        g.players[1].battle.push(inst(10, &["T-RB"])); // red+blue Digimon
        g.players[1].battle.push(inst(11, &["T-YT"])); // yellow Tamer → 3 distinct colours total
        let my_deck_before = g.players[0].deck.len();
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // no §8-1-3 draw for a direct hand play → my deck drops only by the 3 trashed.
        assert_eq!(
            c.players[0].deck.len(),
            my_deck_before - 3,
            "my deck: 3 trashed"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before - 3,
            "opponent deck: 3 trashed"
        );
        // 6 cards trashed total → +6000 DP this turn → Velgrmon (7000) at 13000.
        let played_iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT18-079"))
            .expect("Velgrmon on the field")
            .iid;
        assert_eq!(
            crate::effective_dp(c, &reg, played_iid),
            7000 + 6000,
            "+1000 per trashed card from [On Play]"
        );
    }

    // [End of Attack]: by deleting a Lv≤4 purple Digimon, delete all opponent Digimon at the lowest level.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the cost Digimon evades ⇒ the "by deleting" cost was not executed ⇒ NO
    // opponent Digimon is deleted at all.
    #[test]
    fn an_evaded_cost_withholds_the_mass_deletion() {
        let reg = Registry::new(vec![&CARD, &EVADER, &PURPLE4, &OPP_LV3, &OPP_LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-079"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(12, &["T-O5"]));
        g.players[1].security = vec![SecCard {
            card: "T-JUNK".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the cost Digimon evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the lowest-level opponent survives"
        );
    }

    #[test]
    fn end_of_attack_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &PURPLE4, &OPP_LV3, &OPP_LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        // Velgrmon on the field (its own [End of Attack] box).
        g.players[0].battle.push(inst(1, &["BT18-079"]));
        // A Lv.3 purple Digimon to pay the delete cost.
        g.players[0].battle.push(inst(2, &["T-P3"]));
        g.players[1].battle.push(inst(10, &["T-O3"])); // Lv.3 (lowest)
        g.players[1].battle.push(inst(11, &["T-O3"])); // Lv.3 (lowest)
        g.players[1].battle.push(inst(12, &["T-O5"])); // Lv.5
        g.players[1].security = vec![SecCard {
            card: "T-JUNK".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        // Velgrmon attacks the player → at end of attack the box fires.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the purple cost Digimon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 opponent deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the other Lv.3 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 opponent survived"
        );
    }

    #[test]
    fn spirit_and_named_lines() {
        // The spirit line is name-keyed onto [Koichi Kimura], cost 3.
        let s = CARD.digivolve_onto_tamer.first().expect("a spirit line");
        assert_eq!(s.names, &["木村輝一"]);
        assert!(matches!(s.cost, SpiritCost::Memory(3)));
        // The [Duskmon] named Digimon line, cost 1.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ダスクモン") && r.cost == 1)
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "木村輝一",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT18-079".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(0)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-079"),
            "the Hybrid stacked onto the Tamer"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }

    #[test]
    fn printed_tamer_routes_accept_each_color_and_the_named_tamer() {
        let cases = [
            (&crate::cards::card_bt14_087::CARD, Some(4)),
            (&crate::cards::card_bt7_091::CARD, Some(3)),
            (&crate::cards::card_bt14_088::CARD, None),
        ];
        let mut defs = vec![&CARD];
        defs.extend(cases.iter().map(|(source, _)| *source));
        let reg = Registry::new(defs);
        for (source, cost) in cases {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 4];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action),
                cost.is_some(),
                "printed Tamer eligibility for {}",
                source.number,
            );
            let Some(cost) = cost else { continue };
            let mut engine = Engine::new(g, &reg);
            let mut result = engine.act(action);
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let kind = &engine.decision().expect("decision").kind;
                let answer = match kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => crate::card_test_choices::first_complete_selection(kind),
                };
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            let committed = engine.committed();
            assert_eq!(
                committed.players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number),
            );
            assert_eq!(committed.memory, 10 - cost, "{}", source.number);
        }
    }
}
