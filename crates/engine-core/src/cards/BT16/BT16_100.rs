//! BT16-100 Thunderflame Crusher（喰雷炎砕破） — Option / Purple/Yellow / play cost 6
//! [Effect]
//!   While you have a Digimon or Tamer with [Pulsemon] in its text, you may ignore this card's color
//!     requirements.
//!   When this card would be used, by trashing cards from the top of your security stack, up to having
//!     3 left, reduce the cost by 2 for each card trashed.
//!   [Main] Delete 1 of your opponent's level 5 or lower Digimon. Then, if you have 2 or fewer security
//!     cards, place this card at the bottom of your security stack.
//! [Inherited] (none)
//! [Security] 1 of your opponent's Digimon gets -15000 DP for the turn.
//! Q&A: Q2697 — you MAY trash FEWER than the maximum (e.g. with 5 security, trash just 1 → cost −2);
//!   the trash count is up to you, down to a floor of 3 left.
//!
//! Whole-card ownership. Boxes:
//! - colour waiver (A6 `color_waiver`): live while the controller has a Digimon OR Tamer with
//!   [Pulsemon] in its TEXT (a printed-effect-string scan — the BT16 in-text predicate, NOT a name
//!   scan).
//! - `[WouldUse]` (`When::WouldBeUsed` + `ActiveAt::IncomingOptionUse`): "by trashing N cards from the top of your
//!   security stack (down to 3 left), reduce the use cost by 2 × N." A labeled pick of HOW MANY to
//!   trash (0..=max, where max = `security.len().saturating_sub(3)`, Q2697 may trash fewer) → returns
//!   `Outcome::Prevent{ cost_sequence: [Op::TrashSecurityTop{n}], replace: Replace::ReduceUseCost(2*n) }`. The
//!   trash is `player`'s OWN security (`Op::TrashSecurityTop{ player: controller }`).
//! - `[Main]` (`ActiveAt::Hand`): "delete 1 opponent Lv.≤5 Digimon. Then, if you have 2 or fewer
//!   security cards, place this card at the bottom of your security stack." §3-1-3-5: a placement into
//!   security with no "face up" is FACE DOWN. The bottom marker shares immediate ownership and
//!   insertion restrictions with the existing top marker, and suppresses default trash only on success.
//! - `[Security]`: 1 opponent Digimon −15000 DP for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_100::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_100::SEC_DP_PICK;
use crate::decision::prompt::catalog::bt16_100::WOULD_USE_TRASH;

/// color_waiver: a battle-area Digimon OR Tamer (Tamers sit in the battle area too) whose top card
/// "has [Pulsemon] in its text". The in-text predicate is the SHARED `has_pulsemon_in_text`
/// built for the BT16 Pulsemon archetype (SCOPE.md §4 — a static printed-text FACT, modelled per-card
/// like `prints_save`, NOT a runtime name scan; engine-core has no parsed card text). Cross-batch
/// dependency: this helper is provided by the Pulsemon-mechanism / Batch-C work.
fn pulsemon_text_in_play(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        (d.is_digimon() || d.is_tamer())
            && crate::card_query::catalog::bt16_100::TEXT_PULSEMON.matches(d)
    })
}

/// `[WouldUse]` (Q2697): "by trashing N (0..=max) cards from the top of your security, reduce the use
/// cost by 2N", where max = security size − 3 (can't go below 3 left). A labeled pick of N.
static WOULD_USE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::TrashOwnSecurityToLimit {
        keep: 3,
        prompt: &WOULD_USE_TRASH,
    }),
    benefit: &EffectStage::Replace(|_, input| {
        Replace::ReduceUseCost(
            input
                .paid()
                .map_or(0, |paid| 2 * paid.applied().count(0) as i32),
        )
    }),
});

fn main_thunderflame(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            |ctx, _applied| place_self_if_two_or_fewer(ctx),
        ));
    }
    place_self_if_two_or_fewer(ctx)
}

fn place_self_if_two_or_fewer(ctx: &Ctx) -> RunResult {
    // This independent condition reads after the complete deletion, including its Would window.
    // The used Option lands once at the bottom, after the complete deletion window.
    Ok(if ctx.game.security_len(ctx.controller) <= 2 {
        Outcome::Sequence(vec![Op::PlaceThisCardFaceDownOnSecurityBottom])
    } else {
        Outcome::Nothing
    })
}

fn security_thunderflame(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_DP_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -15000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT16-100",
    name: "喰雷炎砕破",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(6),
    color_waiver: Some(pulsemon_text_in_play),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] 1 of your opponent's Digimon gets -15000 DP for the turn.",
                "【セキュリティ】ターン終了まで、相手のデジモン1体をDP-15000。",
                "【安全區】在回合結束前，對方1隻數碼寶貝的DP值-15000。",
                "【安防】直到回合结束为止，对方1只数码宝贝的DP-15000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's level 5 or lower Digimon. Then, if you have 2 or fewer security cards, place this card at the bottom of your security stack.",
                "【メイン】Lv.5以下の相手のデジモン1体を消滅させる。その後、自分のセキュリティが2枚以下なら、このカードを自分のセキュリティの下に置く。",
                "【主要】消滅對方1隻Lv.5以下的數碼寶貝。之後，若我方安全區卡片在2張以下，將這張卡片放置在我方安全區下面。",
                "【主要】消灭对方1只等级不高于Lv.5的数码宝贝。此后，若我方持有的安防卡牌不多于2张，则将此卡牌置于我方的安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be used, by trashing cards from the top of your security stack, up to having 3 left, reduce the cost by 2 for each card trashed.",
                "このカードを使用するとき、自分のセキュリティを3枚になるまで上から破棄することで、破棄した1枚ごとに支払う使用コスト-2。",
                "使用此張卡片時，從我方安全區上面廢除卡片至3張為止，每廢除1張耗費的消耗值-2。",
                "当将要使用此卡牌时，可丢弃我方安防区最上方的卡牌直到安防卡牌变成3张，每丢弃1张使需支付的费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::staged_incoming_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &WOULD_USE_STAGES,
        }),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_thunderflame(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_thunderflame(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LE5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LV6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PURP3: CardDef = CardDef {
        number: "T-P3",
        name: "Purpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELL3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &OPP_LE5, &OPP_LV6, &PURP3, &YELL3])
    }

    // [WouldUse] Q2697: with 5 security, trash 1 → cost reduced by 2 (6 → 4). Then [Main] deletes a
    // Lv.≤5 opponent Digimon.
    #[test]
    fn would_use_trashes_security_reduces_cost_and_deletes() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0; // start at 0 → after paying the use cost, memory swings to p1 by -cost
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-P3")); // purple §4-22
        g.players[0].battle.push(inst(2, "T-Y3")); // yellow §4-22 (Purple/Yellow Option needs both)
        g.players[0].hand = vec!["BT16-100".into()];
        g.players[0].security = vec![
            sec("T-P3"),
            sec("T-P3"),
            sec("T-P3"),
            sec("T-P3"),
            sec("T-P3"),
        ];
        g.players[1].battle.push(inst(10, "T-O5")); // Lv.5 (deletable)
        g.players[1].battle.push(inst(11, "T-O6")); // Lv.6 (NOT deletable)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // [WouldUse]: trash 1 security (count = 1).
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(1)),
                // [Main] delete pick: the Lv.5 Digimon.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            4,
            "1 security card trashed (Q2697)"
        );
        assert_eq!(c.memory, -4, "use cost 6 reduced by 2 = 4 paid");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 Digimon survives (>Lv.5)"
        );
    }

    // [Main]: with ≤2 security, the used card is placed face down at the bottom.
    // With 5 security it falls to the normal used-Option trash.
    #[test]
    fn main_places_self_on_security_when_two_or_fewer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-P3"));
        g.players[0].battle.push(inst(2, "T-Y3")); // yellow §4-22 (Purple/Yellow Option needs both)
        g.players[0].hand = vec!["BT16-100".into()];
        g.players[0].security = vec![sec("T-P3"), sec("T-P3")]; // exactly 2 → place self
        g.players[1].battle.push(inst(10, "T-O5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 Digimon deleted"
        );
        assert_eq!(r, StepResult::Idle);
        assert_eq!(c.players[0].security[0].card, CARD.number);
        assert!(c.players[0].security.iter().all(|card| !card.faceup));
        assert_eq!(
            c.players[0].security[1..]
                .iter()
                .map(|c| c.card.as_str())
                .collect::<Vec<_>>(),
            ["T-P3", "T-P3"]
        );
        // The used Option was redirected onto security (face down) — not in the trash.
        assert_eq!(
            c.players[0].security.len(),
            3,
            "the Option placed onto security (2 → 3)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT16-100"),
            "the Option was NOT trashed"
        );
    }

    // [Main]: with >2 security, the used Option falls to the trash (no self-placement).
    #[test]
    fn main_no_place_when_more_than_two_security() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-P3"));
        g.players[0].battle.push(inst(2, "T-Y3")); // yellow §4-22 (Purple/Yellow Option needs both)
        g.players[0].hand = vec!["BT16-100".into()];
        g.players[0].security = vec![sec("T-P3"), sec("T-P3"), sec("T-P3")]; // 3 → NOT placed
        g.players[1].battle.push(inst(10, "T-O5"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "security unchanged (no self-placement)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT16-100"),
            "the Option went to the trash"
        );
    }

    // color_waiver: the `color_waiver` predicate is wired (the in-text [Pulsemon] match itself reads a
    // per-card static flag the shared `has_pulsemon_in_text` helper consumes — exercised by that
    // helper's own tests / the BT16 Pulsemon cards; here we confirm the field is set on this card).
    #[test]
    fn color_waiver_is_wired() {
        assert!(
            CARD.color_waiver.is_some(),
            "the [Pulsemon]-text colour waiver is wired"
        );
    }

    // box2 [Security]: revealed on security off an attack, gives an opp Digimon -15000 DP for the turn.
    #[test]
    fn security_minus_15000_dp() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-O5")); // attacker (9000 DP)
        g.players[1].security = vec![sec("BT16-100")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            0,
            "attacker DP floored to 0 (9000 − 15000)"
        );
    }
    #[test]
    fn would_delete_security_changes_are_seen_before_the_self_placement_condition() {
        static RECOVER: CardDef = CardDef {
            number: "T-REC",
            name: "WouldRecover",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromDeck { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURP3, &YELL3, &RECOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle = vec![inst(1, PURP3.number), inst(2, YELL3.number)];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![sec(PURP3.number); 2];
        g.players[0].deck = vec![YELL3.number.into()];
        g.players[1].battle.push(inst(10, RECOVER.number));
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        let g = e.committed();
        assert!(g.players[1].battle.is_empty());
        assert!(g.players[0].deck.is_empty());
        assert_eq!(
            g.players[0].security.len(),
            3,
            "the pre-delete count of two cannot authorize a placement"
        );
        assert!(
            g.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &CARD.number.to_string())
        );
    }
}
