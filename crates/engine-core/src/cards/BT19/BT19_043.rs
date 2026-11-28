//! BT19-043 Lucemon (X Antibody).
//! digimon; yellow, purple; play cost 14; level 6; DP 14000.
//! Traits: Demon Lord, X Antibody, Seven Great Demon Lords.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! yellow/purple Lv.5: Cost 6.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 or higher w/[Lucemon] in name: Cost 3
//! [All Turns] [Once Per Turn] When this Digimon would leave the battle area, if a card with [Lucemon] in its name is in this Digimon's digivolution cards, by trashing both players' top security cards, it doesn't leave.[End of Your Turn] [Once Per Turn] Your opponent may trash their top security card. If this effect didn't trash, ＜Recovery +1 ≪Deck≫＞ and delete 1 of their Digimon or Tamers.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::bt19_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_043::DELETE_PROMPT;
use crate::decision::prompt::catalog::bt19_043::OPP_TRASH_GATE;
use crate::decision::prompt::catalog::bt19_043::PREVENT_GATE;

/// "a card with [Lucemon] in its name is in this Digimon's DIGIVOLUTION CARDS" — scanned over the
/// under-cards ONLY (stack below the active top, §4-3-2; the top is Lucemon (X Antibody) itself).
fn lucemon_in_digivolution_cards(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_CONTAINS_LUCEMON.matches(&d))
    })
}

/// The opponent's battle-area "Digimon or Tamer" instances (field Digimon incl. egg §4-3-1, or a
/// Tamer) — the delete-target set the AND-only `Filter` can't express.
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

// [All Turns][OPT] WouldLeave self-prevent: if [Lucemon] is among the digivolution cards, by trashing
// both players' top security cards, this Digimon doesn't leave.
static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-trigger
        }
        if !lucemon_in_digivolution_cards(ctx, me) {
            return false; // condition: a [Lucemon]-named digivolution card
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::Prepared(IndependentCosts::new(
            CostStep::trash_security(1),
            CostStep::trash_opponent_security(1),
        )),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

// [End of Your Turn][OPT]: the opponent may trash their top security card. If they didn't,
// ＜Recovery +1 ≪Deck≫＞ and delete 1 of their Digimon or Tamers.
fn end_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let me = ctx.controller;
    let opp = 1 - me;
    // "Your opponent MAY trash their top security card" — the OPPONENT's yes/no over a card the
    // text already names. §3-7-2 / §3-1-2-2-1: neither player may look at the stack's content or
    // order, and no text here authorises one (§1-3-1), so this is a decision, not a zone pick.
    let opp_trashes =
        ctx.game.security_len(opp) > 0 && ctx.pick_yesno_for_prompt(opp, &OPP_TRASH_GATE)?;
    if opp_trashes {
        return Ok(Outcome::then_sequence(
            vec![Op::TrashSecurityTop { player: opp, n: 1 }],
            |ctx, applied| {
                if applied.count(0) == 0 {
                    recover_then_delete(ctx)
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        ));
    }
    recover_then_delete(ctx)
}

fn recover_then_delete(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            let targets = opponent_digimon_or_tamer(ctx);
            let Some(iid) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &DELETE_PROMPT)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-043",
    name: "ルーチェモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        // Printed Yellow·Purple Lv.5 cost-6 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 or higher w/[Lucemon] in name: Cost 3.
        // The engine matches `level` exactly, so "Lv.5 or higher" expands to Lv.5/6/7 (the max level).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ルーチェモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(6),
            cost: 3,
            name: Some("ルーチェモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(7),
            cost: 3,
            name: Some("ルーチェモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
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
                "[End of Your Turn] [Once Per Turn] Your opponent may trash their top security card. If this effect didn't trash, ＜Recovery +1 ≪Deck≫＞ and delete 1 of their Digimon or Tamers.",
                "【自分のターン終了時】[ターンに1回]相手は自身のセキュリティを上から1枚破棄できる。この効果で破棄しなかったなら、≪リカバリー+1《デッキ》≫し、相手のデジモン/テイマー1体を消滅させる。",
                "【我方回合結束時】［每回合1次］對方可從自身安全區最上面廢除1張卡片。若以此效果沒有廢除，《復活+1《卡組》》、消滅對方1隻數碼寶貝/馴獸師。",
                "【我方的回合结束时】[每回合1次]对方可以丢弃其安防区最上方的1张卡牌。若通过此效果没有丢弃，则《恢复+1〈卡组〉》，并消灭对方的1只数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, if a card with [Lucemon] in its name is in this Digimon's digivolution cards, by trashing both players' top security cards, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、このデジモンの進化元に名称に「ルーチェモン」を含むカードがあるなら、お互いのセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，若此數碼寶貝的進化元中有名稱包含「光明獸」的卡片，雙方從安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，若此数码宝贝进化源中存在名称中包含“光明兽”的卡牌，则可丢弃双方安防区最上方的1张卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Lucemon]-named digivolution under-card (the special-digivolve source / the prevent condition).
    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン: Falldown Mode",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        attribute: Attribute::Virus,
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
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
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SECMON: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn sec(card: &str) -> SecCard {
        SecCard::down((card.to_string()).into())
    }

    #[test]
    fn digivolve_lines_split_and_special() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 6)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 6)
        );
        // "Lv.5 or higher w/[Lucemon] in name: cost 3" expanded to Lv.5/6/7.
        for lv in [5u8, 6, 7] {
            assert!(
                CARD.digivolve
                    .iter()
                    .any(|r| r.level == Some(lv) && r.name == Some("ルーチェモン") && r.cost == 3),
                "special line present for Lv.{lv}"
            );
        }
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "the trait is hyphenated"
        );
        assert_eq!(
            CARD.name, "ルーチェモンX抗体",
            "the card NAME keeps the space"
        );
    }

    // [All Turns]: an opponent effect deletes Lucemon X (which has a [Lucemon] digivolution card) →
    // trash BOTH players' top security → it doesn't leave.
    #[test]
    fn would_leave_prevented_by_trashing_both_securities() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP_DELETE, &SECMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        // Lucemon X on TOP of a [Lucemon]-named digivolution card.
        g.players[0].battle.push(inst(1, &["T-LUCE", "BT19-043"]));
        g.players[0].security = vec![sec("T-SEC"), sec("T-SEC")]; // your top sec
        g.players[1].security = vec![sec("T-SEC"), sec("T-SEC")]; // opp top sec
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: trash both top securities to prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Lucemon X did NOT leave"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "your top security was trashed (cost)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security was trashed (cost)"
        );
    }

    // Q3096: with the opponent at 0 security cards the prevent is NOT offered (the cost can't be met),
    // so Lucemon X leaves.
    #[test]
    fn no_prevent_when_opponent_has_no_security() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP_DELETE, &SECMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LUCE", "BT19-043"]));
        g.players[0].security = vec![sec("T-SEC")];
        // opponent has NO security → can't pay → no offer (Q3096).
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !any_gate,
            "no prevent offer when the opponent's security can't be trashed (Q3096)"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Lucemon X left (couldn't prevent)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "your security untouched (no cost paid)"
        );
    }

    // No [Lucemon] digivolution card (hard-played, no under-cards) → the prevent is never offered.
    #[test]
    fn no_prevent_without_lucemon_under() {
        let reg = Registry::new(vec![&CARD, &OPP_DELETE, &SECMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-043"])); // no digivolution cards
        g.players[0].security = vec![sec("T-SEC")];
        g.players[1].security = vec![sec("T-SEC")];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !any_gate,
            "no [Lucemon] digivolution card → no prevent offer"
        );
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Lucemon X left"
        );
    }

    // [End of Your Turn]: the opponent DECLINES → ＜Recovery +1＞ AND delete 1 of their Digimon/Tamers.
    #[test]
    fn end_of_turn_opponent_declines_recovery_and_delete() {
        let reg = Registry::new(vec![&CARD, &OPP, &SECMON]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn] for p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-signed: memory on opponent side → the turn ends on AdvancePhase
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-043"]));
        g.players[0].deck = vec!["T-SEC".into()]; // the ＜Recovery＞ card
        g.players[1].battle.push(inst(20, &["T-OPP"])); // the delete target
        g.players[1].security = vec![sec("T-SEC"), sec("T-SEC")];
        let p0_sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut opp_saw_a_card_list = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            // §3-7-2 / §3-1-2-2-1: the opponent is asked a question, never shown their own
            // security stack's content or order.
            opp_saw_a_card_list |=
                d.chooser == 1 && matches!(d.kind, DecisionKind::ChooseCards { .. });
            r = match d.kind.selection_kind().clone() {
                // The opponent (chooser == 1) declines trashing their security.
                DecisionKind::YesNo if d.chooser == 1 => e.answer_choice(Answer::Bool(false)),
                // The controller (chooser == 0) picks the opp Digimon to delete.
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].security.len(), p0_sec_before + 1);
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !opp_saw_a_card_list,
            "§3-1-2-2-1: the opponent's security stack was listed to them"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            p0_sec_before + 1,
            "＜Recovery +1＞ added a card to your security (opponent didn't trash)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent's Digimon was deleted"
        );
    }

    // [End of Your Turn]: the opponent TRASHES their top security → no ＜Recovery＞, no delete.
    #[test]
    fn end_of_turn_opponent_trashes_no_recovery_no_delete() {
        let reg = Registry::new(vec![&CARD, &OPP, &SECMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-043"]));
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].security = vec![sec("T-SEC"), sec("T-SEC")];
        let p0_sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // The opponent accepts: their top security card is trashed.
                DecisionKind::YesNo if d.chooser == 1 => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent trashed their top security"
        );
        assert_eq!(
            c.players[0].security.len(),
            p0_sec_before,
            "no ＜Recovery＞ (opponent trashed)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "no delete (opponent trashed)"
        );
    }
}
