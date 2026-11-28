//! BT18-098 Dragon's Roar（ドラゴンズロア） — option / yellow·red / Lv.— / DP — / play 5 / — / — / (none).
//! Digivolve: (none).
//! Effect: このカードがセキュリティから破棄されたとき、このカードの【セキュリティ】効果を発揮する。特徴に「データ種」/「ウィッチェルニー」を持つ黄の自分のデジモンがいる間、このカードは色条件を無視できる。【メイン】自分のセキュリティを上から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-6000。その後、自分のセキュリティが2枚以下なら、このカードをセキュリティの下に置く。
//! Inherited: (none)
//! Security: 【セキュリティ】DP6000以下の相手のデジモン1体を消滅させる。その後、自分のセキュリティが0枚なら、≪リカバリー+1《デッキ》≫。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_098::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt18_098::MAIN_GATE;
use crate::decision::prompt::catalog::bt18_098::SEC_DELETE_PICK;

/// `color_waiver`: while the controller has a YELLOW Digimon with the [Data] OR [Witchelny] trait.
/// NOTE [Data] is the attribute cell — §2-3-2 makes it a trait, so read `base_traits`.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_digimon()
            && d.has_color(Color::Yellow)
            && (crate::card_query::catalog::bt18_098::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt18_098::TRAIT_EXACT_2.matches(&d))
    })
}

const MAIN_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        let has_sec = ctx.game.security_len(p) > 0;
        if !has_sec {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
            {
                ops.push(Op::ModifyDp {
                    iid: target,
                    delta: -6000,
                    duration: until_their_turn_end(ctx),
                });
            }
            if ops.is_empty() {
                return place_self_if_low_security(ctx);
            }
            Ok(Outcome::then_sequence(ops, |ctx, _| {
                place_self_if_low_security(ctx)
            }))
        }),
    }),
};

fn security_effect(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 opponent Digimon with 6000 DP or less."
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &SEC_DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid });
    }
    if ops.is_empty() {
        return recover_if_empty(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| recover_if_empty(ctx)))
}

fn place_self_if_low_security(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) <= 2 {
        Outcome::Sequence(vec![Op::PlaceThisCardFaceDownOnSecurityBottom])
    } else {
        Outcome::Nothing
    })
}

fn recover_if_empty(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) == 0 {
        Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT18-098",
    name: "ドラゴンズロア",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Red],
    play_cost: CardNumber::new(5),
    color_waiver: Some(waiver),
    security_effects_on_effect_trash: true,
    effect_texts: &[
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
                "[Main] By trashing your top security card, 1 of your opponent's Digimon gets -6000 DP until the end of their turn. Then, if you have 2 or fewer security cards, place this card as your bottom security card.",
                "【メイン】自分のセキュリティを上から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-6000。その後、自分のセキュリティが2枚以下なら、このカードをセキュリティの下に置く。",
                "【主要】從我方安全區最上面廢除1張卡片，並在對方回合結束前，對方1隻數碼寶貝的DP值-6000。之後，若我方安全區卡片在2張以下，將這張卡片放置在安全區下面。",
                "【主要】可丢弃我方安防区最上方的1张卡牌，直到对方的回合结束为止，对方1只数码宝贝的DP-6000。此后，若我方持有的安防卡牌不多于2张，则将此卡牌置于安防区的最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with 6000 DP or less. Then, if you have 0 security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【セキュリティ】DP6000以下の相手のデジモン1体を消滅させる。その後、自分のセキュリティが0枚なら、≪リカバリー+1《デッキ》≫。",
                "【安全區】效果。\n【安全區】消滅對方1隻DP值6000以下數碼寶貝。之後，若我方安全區卡片0張，《復活+1《卡組》》。",
                "【安防】消灭对方1只DP不高于6000的数码宝贝。此后，若我方持有0张安防卡牌，则《恢复+1〈卡组〉》。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_EFFECT_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP6000: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP12000: CardDef = CardDef {
        number: "T-O12",
        name: "Opp12mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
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
    static DATA_YELLOW: CardDef = CardDef {
        number: "T-DY",
        name: "DataYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trash own top security → opponent Digimon -6000 DP; then (≤2 sec) place this in security.
    #[test]
    fn main_trashes_security_and_debuffs_then_places() {
        let reg = Registry::new(vec![&CARD, &DATA_YELLOW, &OPP12000, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-098".into()];
        // A Yellow [Data] Digimon triggers the Option's colour waiver (no Yellow·Red field colours).
        g.players[0].battle.push(inst(1, &["T-DY"]));
        g.players[0].security = vec!["T-DY".into(), "T-JUNK".into()]; // trash the top; preserve the old bottom
        g.players[1].battle.push(inst(20, &["T-O12"])); // 12000 DP
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            12000 - 6000,
            "opponent Digimon -6000 DP"
        );
        // ≤2 security after the trash → the Option is placed back into security (its own card moved
        // there face-down below the surviving security card).
        assert_eq!(
            c.players[0].security.len(),
            2,
            "placed back into security (≤2 after trash)"
        );
        assert_eq!(r, StepResult::Idle);
        assert_eq!(c.players[0].security[0].card, CARD.number);
        assert_eq!(c.players[0].security[1].card, DATA_YELLOW.number);
        assert!(c.players[0].security.iter().all(|card| !card.faceup));
        assert!(
            c.players[0].hand.is_empty(),
            "the Option left the hand (used)"
        );
    }

    // §15-7-5: an opponent with no Digimon is the benefit being empty — the cost's gate is still
    // offered, the security card is really trashed, the "then" rider still runs (Q3050 hangs it on
    // the cost, not on the debuff), and no "processing condition unmet" is reported.
    #[test]
    fn the_main_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &DATA_YELLOW, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-098".into()];
        g.players[0].battle.push(inst(1, &["T-DY"]));
        g.players[0].security = vec!["T-JUNK".into()];
        // p1 has no Digimon at all.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                    == Some(&MAIN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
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
                        == Some(&MAIN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the main gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-JUNK"),
            "the cost was really paid (top security trashed)"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "BT18-098"),
            "the \"then\" rider still placed this card into security"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security] (driven via the engine's security check): delete an opponent ≤6000 DP; with 0
    // security after, ＜Recovery +1＞ tops the security back up from the deck.
    #[test]
    fn security_deletes_small_then_recovers() {
        let reg = Registry::new(vec![&CARD, &OPP6000, &OPP12000, &JUNK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — player 0 is the defender whose security is checked
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // p1's side (turn=1) — positive memory would end the turn and bar the attack
        g.next_iid = 30;
        // Player 0 has exactly this Option as their only security card; an attacker hits the player.
        g.players[0].security = vec!["BT18-098".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[0].battle.push(inst(5, &["T-O6"])); // a small friendly Digimon (unused)
        g.players[1].battle.push(inst(20, &["T-O6"])); // the ≤6000 attacker (deletable)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut deleted_offered = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    deleted_offered = true;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            deleted_offered,
            "the [Security] delete targeted the ≤6000 attacker"
        );
        let c = e.committed();
        // The deleted attacker is gone, and ＜Recovery +1＞ refilled security from the deck.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent ≤6000 Digimon deleted"
        );
        assert!(
            !c.players[0].security.is_empty(),
            "＜Recovery +1＞ topped security back up (0 security → +1 from deck)"
        );
    }

    // Regression: the waiver's "a yellow Digimon with [Data]" is the Digimon's CURRENT
    // colour. A printed-blue [Data] Digimon an effect made yellow (§2-2 gained colour, Q1728) IS
    // yellow — the Yellow·Red Option is usable with no red source at all (only the waiver admits
    // it). (The printed read answered "blue": no waiver, the use was not even offered.)
    #[test]
    fn waiver_with_a_data_digimon_that_is_yellow_only_by_effect() {
        static DATA_BLUE: CardDef = CardDef {
            number: "T-DB",
            name: "DataBluemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            attribute: Attribute::Data,
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DATA_BLUE, &OPP12000, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-098".into()];
        let mut src = inst(1, &["T-DB"]); // printed BLUE
        src.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(src);
        g.players[0].security = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(20, &["T-O12"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            12000 - 6000,
            "the Digimon is yellow NOW ⇒ the waiver admits the use ⇒ -6000 landed"
        );
    }

    #[test]
    fn waiver_with_yellow_data_digimon() {
        let reg = Registry::new(vec![&CARD, &DATA_YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DY"]));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, 0, 0);
        assert!(waiver(&pctx), "colour waived with a yellow [Data] Digimon");
    }
    #[test]
    fn security_rechecks_security_after_the_victims_would_effect() {
        static FOE: CardDef = CardDef {
            number: "T-SEC-GIVER",
            name: "SecurityGiver",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck {
                                player: 1 - ctx.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &JUNK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.players[1].battle.push(inst(1, &[FOE.number]));
        g.players[0].security = vec![CARD.number.into()];
        g.players[0].deck = vec![JUNK.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert!(e.game().players[1].battle.is_empty());
        assert_eq!(e.game().players[0].security.len(), 1);
        assert_eq!(
            e.game().players[0].deck.len(),
            2,
            "only the Would effect recovers"
        );
    }
}
