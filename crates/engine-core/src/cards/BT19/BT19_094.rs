//! BT19-094 Seventh Divine Cruz（セブンス・ディバイン・クルス） — Option / Yellow·Purple / play cost 7 / [Seven Great Demon Lords].
//! Effect:
//!   [Trash] [Your Turn] When any of your Digimon digivolve into [Lucemon (X Antibody)], by returning
//!     this card to the bottom of the deck, your opponent may trash their top security card. If this
//!     effect didn't trash, ＜Recovery +1 ≪Deck≫＞.
//!   [Main] Delete your opponent's Digimon until they have as many as you have security cards. If this
//!     effect deleted, ＜Recovery +1 ≪Deck≫＞.
//! Inherited: (none)
//! Security: [Security] You may play 1 [Lucemon] from your trash without paying the cost.
//! Q&A: Q3167 — if the opponent doesn't trash a security card for the {Trash} effect, YOU (the
//!   controller) perform the ＜Recovery＞. Q3168 — with 0 security cards, the [Main] deletes opponent
//!   Digimon until they have 0 left. Q5551/Q5552 — a {Trash} effect activates from the trash, and on a
//!   simultaneous digivolve-into trigger the player chooses the activation order.

use crate::card_query::catalog::bt19_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_094::ACTIVATE_GATE;
use crate::decision::prompt::catalog::bt19_094::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_094::OPP_TRASH_GATE;

/// A [Lucemon] Digimon card (exact name, alias-aware) — the [Security] play-from-trash predicate.
fn lucemon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

// [Trash][Your Turn] reactor: when one of your Digimon digivolves into [Lucemon (X Antibody)].
const TRASH_WHEN_DIGIVOLVE_INTO_LUCEMON_X_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        // "any of YOUR Digimon" — the digivolving instance must be the controller's.
        if crate::find_instance(ctx.game, &iid).is_none_or(|(p, _)| p != ctx.controller) {
            return false;
        }
        // "digivolve INTO [Lucemon (X Antibody)]" — the resulting top card.
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        {
            return false;
        }

        // Use the original source; another same-number copy cannot replace it.
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };
        // A {Trash} effect is activated by choice (Q5551) — labeled gate, the cost being the self-return.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ACTIVATE_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| {
            let me = ctx.controller;

            // "your opponent MAY trash their top security card" — the OPPONENT's yes/no over a card the
            // text already names. §3-7-2 / §3-1-2-2-1: neither player may look at the stack's content or
            // order, and no text here authorises one (§1-3-1), so this is a decision, not a zone pick.
            let opp = 1 - me;
            let opp_trashes = ctx.game.security_len(opp) > 0
                && ctx.pick_yesno_for_prompt(opp, &OPP_TRASH_GATE)?;
            if opp_trashes {
                return Ok(Outcome::then_sequence(
                    vec![Op::TrashSecurityTop { player: opp, n: 1 }],
                    move |_ctx, applied| {
                        Ok(if applied.count(0) == 0 {
                            Outcome::Sequence(vec![Op::ToSecurityFromDeck { player: me, n: 1 }])
                        } else {
                            Outcome::Nothing
                        })
                    },
                ));
            }
            Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                player: me,
                n: 1,
            }]))
        }),
    }),
};

// [Main]: delete opponent Digimon down to your security count; if it deleted, ＜Recovery +1 ≪Deck≫＞.
fn main_effect(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let my_sec = ctx.game.security_len(me);
    let n = opp_digimon.len().saturating_sub(my_sec);
    if n == 0 {
        return Ok(Outcome::Nothing); // already at/below your security count → nothing to delete
    }
    let n = n as u8;
    let targets = ctx.pick_from_iids_prompt(opp_digimon, n, n, &DELETE_PICK)?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let deletes: Vec<Op> = Simultaneous::Delete { targets }.into_ops();
    // "If this effect deleted, ＜Recovery +1 ≪Deck≫＞" — judged by the ACTUAL deletions (Q3169).
    Ok(Outcome::then_sequence(deletes, move |_ctx, applied| {
        Ok(if applied.deleted_count() > 0 {
            Outcome::Sequence(vec![Op::ToSecurityFromDeck { player: me, n: 1 }])
        } else {
            Outcome::Nothing
        })
    }))
}

// [Security]: optionally play 1 [Lucemon] Digimon from your trash for free.
fn security(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], lucemon_digimon, &SEC_GATE)
}

use crate::decision::prompt::catalog::bt19_094::SEC_GATE;

pub static CARD: CardDef = CardDef {
    number: "BT19-094",
    name: "セブンス・ディバイン・クルス",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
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
                "[Security] You may play 1 [Lucemon] from your trash without paying the cost.",
                "【セキュリティ】自分のトラッシュから、「ルーチェモン」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方廢卡區中，1張「光明獸」不需耗費消耗值即可登場。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张“光明兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete your opponent's Digimon until they have as many as you have security cards. If this effect deleted, ＜Recovery +1 ≪Deck≫＞.",
                "【メイン】自分のセキュリティ枚数と相手のデジモン体数が同じになるように、相手のデジモンを消滅させる。この効果で消滅したなら、≪リカバリー+1《デッキ》≫。",
                "【主要】消滅對方的數碼寶貝，使我方的安全區卡片張數和對方的數碼寶貝數量相同。若以此效果消滅，《復活+1《卡組》》。",
                "【主要】消灭对方数码宝贝直到我方安防卡牌张数与对方数码宝贝的只数相同。若通过此效果完成了消灭，则《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [Your Turn]",
                "[トラッシュ]【自分のターン】",
                "［廢卡區］【我方回合】",
                "[废弃区]【我方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [Your Turn] When any of your Digimon digivolve into [Lucemon (X Antibody)], by returning this card to the bottom of the deck, your opponent may trash their top security card. If this effect didn't trash, ＜Recovery +1 ≪Deck≫＞.",
                "[トラッシュ]【自分のターン】自分のデジモンが「ルーチェモンX抗体」に進化したとき、このカードをデッキの下に戻すことで、相手は自身のセキュリティを上から1枚破棄できる。この効果で破棄しなかったなら、≪リカバリー+1《デッキ》≫。",
                "［廢卡區］【我方回合】我方數碼寶貝進化成「光明獸X抗體」時，將這張卡片放回卡組下面，對方可從自身安全區最上面廢除1張卡片。若以此效果沒有廢除，《復活+1《卡組》》。",
                "[废弃区]【我方的回合】当我方的数码宝贝进化成“光明兽X抗体”时，可将此卡牌放回到卡组最下方，且对方可以丢弃其安防区最上方的1张卡牌。若通过此效果没有丢弃，则《恢复+1〈卡组〉》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_WHEN_DIGIVOLVE_INTO_LUCEMON_X_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 digivolve source.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The digivolve-into target, named "Lucemon (X Antibody)" (no [When Digivolving] of its own).
    static LUCEMON_X: CardDef = CardDef {
        number: "T-LUCX",
        name: "ルーチェモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A plain Lv.6 (NOT named Lucemon X) to prove the name gate.
    static OTHER6: CardDef = CardDef {
        number: "T-OTH6",
        name: "Othersixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
    // A Yellow·Purple field Digimon to satisfy the §4-22 colour requirement for USING the option
    // (Yellow·Purple): a multicolour Digimon meets BOTH needs at once (§9-1-1).
    static YELPUR: CardDef = CardDef {
        number: "T-YP",
        name: "Yelpurmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &SRC, &LUCEMON_X, &OTHER6, &LUCEMON, &OPP, &SECMON, &YELPUR,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard::down((card.to_string()).into())
    }

    // [Trash][Your Turn]: digivolving into [Lucemon (X Antibody)] with BT19-094 in the trash → the gate;
    // yes → return self to deck bottom; the opponent declines → you ＜Recovery +1＞.
    #[test]
    fn trash_reactor_on_digivolve_into_lucemon_x_recovers_when_opp_declines() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // the Lv.5 source
        g.players[0].hand = vec!["T-LUCX".into()]; // digivolve into Lucemon (X Antibody)
        g.players[0].deck = vec!["T-SEC".into(), "T-OPP".into()]; // §8-1-3 draw + the ＜Recovery＞ card
        g.players[0].trash = vec!["BT19-094".into()]; // the {Trash} reactor copy
        g.players[1].security = vec![sec("T-SEC"), sec("T-SEC")];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        let mut opp_saw_a_card_list = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            // §3-7-2 / §3-1-2-2-1: the opponent is asked a question, never shown their own
            // security stack's content or order.
            opp_saw_a_card_list |= d.chooser == 1
                && matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { .. });
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&ACTIVATE_GATE))
            {
                saw_gate = true;
            }
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (d.chooser == 1)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ACTIVATE_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                // the opponent (chooser 1) declines trashing their top security
                DecisionKind::YesNo | DecisionKind::Confirm if d.chooser == 1 => {
                    e.answer_choice(Answer::Bool(false))
                }
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the {{Trash}} activation gate was offered");
        assert!(
            !opp_saw_a_card_list,
            "§3-1-2-2-1: the opponent's security stack was listed to them"
        );
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT19-094"),
            "this card was returned from the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT19-094"),
            "returned to the BOTTOM of the deck"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ (opponent didn't trash, Q3167)"
        );
    }

    // The name gate: digivolving into a NON-[Lucemon (X Antibody)] Lv.6 → the reactor never offers.
    #[test]
    fn trash_reactor_skips_other_digivolutions() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["T-OTH6".into()]; // a different Lv.6
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].trash = vec!["BT19-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no offer when digivolving into a non-[Lucemon (X Antibody)] card"
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|x| x == "BT19-094"),
            "the card stayed in the trash"
        );
    }

    // [Main] (Q3168): with fewer security than the opponent's Digimon, delete the excess (down to your
    // count) and ＜Recovery +1＞.
    #[test]
    fn main_deletes_down_to_security_and_recovers() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-094".into()];
        g.players[0].deck = vec!["T-SEC".into()]; // the ＜Recovery＞ card
        g.players[0].security = vec![sec("T-SEC")]; // 1 security → delete down to 1
        g.players[0].battle.push(inst(1, &["T-YP"])); // §9-1-1 colour requirement for using the option
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        g.players[1].battle.push(inst(12, &["T-OPP"]));
        g.players[1].battle.push(inst(13, &["T-OPP"])); // 3 opponent Digimon → delete 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    assert_eq!(min, 2, "delete exactly 3 − 1 = 2");
                    let picks: Vec<crate::Iid> = options.into_iter().take(2).collect();
                    e.answer_choice(Answer::Iids(picks))
                }
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let remaining = c.players[1].battle.iter().filter(|i| i.iid >= 11).count();
        assert_eq!(
            remaining, 1,
            "the opponent kept as many Digimon as your security count (1)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1＞ (the effect deleted)"
        );
    }

    // Q3169: the only target to delete can't be deleted by effects — it is chosen (the
    // count is forced), survives, and "if this effect deleted" reads false ⇒ NO ＜Recovery +1＞.
    #[test]
    fn main_no_recovery_when_the_only_target_survives() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE, &SECMON, &YELPUR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-094".into()];
        g.players[0].deck = vec!["T-SEC".into()]; // would be the ＜Recovery＞ card
        g.players[0].security = vec![]; // 0 security → delete down to 0
        g.players[0].battle.push(inst(1, &["T-YP"]));
        g.players[1].battle.push(inst(11, &["T-IMM"])); // the sole (immune) target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![11]);
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the immune target was chosen but survives"
        );
        assert_eq!(
            c.players[0].security.len(),
            0,
            "this effect deleted nothing ⇒ no ＜Recovery +1＞ (Q3169)"
        );
    }

    // [Security]: play 1 [Lucemon] from the trash for free.
    #[test]
    fn security_plays_lucemon_from_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP"])); // p0 attacks p1's security
        g.players[1].security = vec!["BT19-094".into()];
        g.players[1].trash = vec!["T-LUCE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SEC_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Default picker: default queue order (ask each gate).
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LUCE")),
            "the [Lucemon] was played for free from the trash"
        );
    }
}
