//! BT24-096 Seventh Graviton（セブンス・グラビトン） — Option / Purple / play cost 7 / [Seven Great Demon Lords].
//! [Effect]
//!   {Trash} [Your Turn] When any of your Digimon digivolve into [Creepymon (X Antibody)], by
//!     returning this card to the bottom of the deck, activate its [Main] effects.
//!   [Main] Delete 1 of your opponent's level 6 or higher Digimon. If this effect didn't delete,
//!     trash the top 3 cards of your opponent's deck.
//! [Security] [Security] Activate this card's [Main] effects.
//!
//! References: Q1814, Q5702, Q5703, §15-4, §15-7, §15-7-5.

use crate::card_query::catalog::bt24_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_096::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_096::TRASH_GATE;

/// The shared [Main] body (effect[1] `[Main]` / effect[2] `[Security]`, and the {Trash} reactor's
/// post-cost step): delete 1 opponent Lv6+ Digimon; if this effect did not ACTUALLY delete (no
/// candidate, or the chosen one survived), mill the opponent's top 3 instead.
fn main_body(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().min_level(6));
    let target = if cands.is_empty() {
        None
    } else {
        ctx.pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
    };
    let opp = 1 - ctx.controller;
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
            player: opp,
            n: 3,
        }]))
    })
}

/// effect[0] `{Trash}[Your Turn]` reactor: your Digimon digivolved into [Creepymon (X Antibody)]
/// → optionally return this card to the deck bottom and run the [Main] body.
const TRASH_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        // "any of YOUR Digimon digivolve into [Creepymon (X Antibody)]" — the digivolving instance
        // is controller-owned and its NEW top is that card (alias-aware).
        let into_creepymon_x = ctx
            .game
            .battle(ctx.controller)
            .find(|i| i.iid() == iid)
            .and_then(|i| top_card_def(ctx.game, ctx.registry, i.iid()))
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
        if !into_creepymon_x {
            return false;
        }
        // Confirm THIS copy is still in the controller's trash (Q5702 — it acts from the trash).
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };
        // The "by" cost is optional (§15-7). §15-7-4: the return cost is what the offer turns on;
        // §15-7-5: what the [Main] body can do is read in the continuation.

        // §15-7: the "by returning this card" cost is step 1; "activate its [Main] effects" is the
        // post-condition, run on the post-cost board (the [Main] body is itself a two-step effect).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| main_body(ctx)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-096",
    name: "セブンス・グラビトン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Delete 1 of your opponent's level 6 or higher Digimon. If this effect didn't delete, trash the top 3 cards of your opponent's deck.",
                "【メイン】Lv.6以上の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のデッキの上から3枚破棄する。",
                "【主要】消滅對方1隻Lv.6以上的數碼寶貝。若以此效果沒有消滅，從對方卡組最上面廢除3張卡片。",
                "【主要】消灭对方1只Lv.6或更高等级的数码宝贝。若通过此效果没有消灭，则丢弃对方卡组最上方的3张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [Your Turn]",
                "{トラッシュ}【自分のターン】",
                "｛廢卡區｝【我方回合】",
                "{废弃区}【我方的回合】",
            )),
            text: PromptText::new(
                "{Trash} [Your Turn] When any of your Digimon digivolve into [Creepymon (X Antibody)], by returning this card to the bottom of the deck, activate its [Main] effects.",
                "{トラッシュ}【自分のターン】自分のデジモンが「デーモンX抗体」に進化したとき、このカードをデッキの下に戻すことで、このカードの【メイン】効果を発揮する。",
                "｛廢卡區｝【我方回合】我方數碼寶貝進化成「究極魔獸X抗體」時，將這張卡片放回卡組下面，並發揮這張卡片的【主要】效果。",
                "{废弃区}【我方的回合】当我方的数码宝贝进化成“究极魔兽X抗体”时，可将此卡牌放回到卡组的最下方，并发动此卡牌的【主要】效果。",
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
                stages: &TRASH_REACTOR_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A "Creepymon (X Antibody)"-named Lv.6 with a purple Lv.5 digivolve line.
    static CREEPY_X: CardDef = CardDef {
        number: "T-CRX",
        name: "デーモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PURP5: CardDef = CardDef {
        number: "T-P5",
        name: "Purp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Trash}: digivolving into [Creepymon (X Antibody)] → return this card to the deck bottom
    // and delete the opponent's Lv.6.
    #[test]
    fn trash_reactor_returns_self_and_deletes() {
        let reg = Registry::new(vec![&CARD, &CREEPY_X, &PURP5, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["T-CRX".into()];
        g.players[0].trash = vec!["BT24-096".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        g.players[1].deck = vec!["T-FILL".into(); 5];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().all(|x| x != "BT24-096"),
            "the copy left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT24-096"),
            "it returned to the deck BOTTOM"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 was deleted"
        );
        assert_eq!(c.players[1].deck.len(), 5, "a delete happened → no mill");
    }

    // The [Main] fallback: no Lv6+ target → trash the opponent's top 3 instead.
    #[test]
    fn main_mills_three_without_lv6_target() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // purple §4-22 field card
        g.players[0].hand = vec!["BT24-096".into()];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].deck.len(),
            2,
            "the opponent's top 3 were trashed"
        );
        assert_eq!(c.players[1].trash.len(), 3);
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT24-096"),
            "the used Option trashed"
        );
    }

    // A Lv.6 that can't be deleted by effects — the "chosen but not deleted" fixture.
    static IMMUNE6: CardDef = CardDef {
        number: "T-IMM6",
        name: "Immune6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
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

    // (Q1814's family): the only Lv6+ opponent Digimon can't be deleted by effects — the
    // [Main] pick is still mandatory, the deletion is prevented, and "this effect didn't delete" is
    // read from the applied report ⇒ the opponent's top 3 deck cards are trashed.
    #[test]
    fn main_mills_three_when_the_only_target_is_deletion_immune() {
        let reg = Registry::new(vec![&CARD, &FILLER, &IMMUNE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // purple §4-22 field card
        g.players[0].hand = vec!["BT24-096".into()];
        g.players[1].battle.push(inst(10, &["T-IMM6"])); // Lv.6 → eligible, but immune
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])], // the mandatory delete pick — the immune Lv.6
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[1].deck.len(),
            2,
            "chosen but not deleted ⇒ the opponent's top 3 were trashed"
        );
        assert_eq!(c.players[1].trash.len(), 3);
    }

    // The {Trash} reactor takes the same two-step path: the return-to-deck cost is paid first, then
    // the [Main] body runs — an immune Lv.6 is chosen, survives, and the mill fires.
    #[test]
    fn trash_reactor_pays_cost_then_mills_when_the_target_is_deletion_immune() {
        let reg = Registry::new(vec![&CARD, &CREEPY_X, &PURP5, &IMMUNE6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["T-CRX".into()];
        g.players[0].trash = vec!["BT24-096".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-IMM6"]));
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),     // the {Trash} "by returning this card" gate
                Answer::Iids(vec![10]), // the [Main] body's mandatory delete pick (post-cost)
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT24-096"),
            "the cost was paid: the copy returned to the deck BOTTOM"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[1].deck.len(),
            2,
            "chosen but not deleted ⇒ the opponent's top 3 were trashed"
        );
    }

    // §15-7-4/-5: no Lv6+ target AND an empty opponent deck → the [Main] body can do nothing, yet
    // the gate is still offered; answering yes really returns this card to the deck bottom.
    #[test]
    fn the_trash_gate_is_offered_when_the_body_can_do_nothing() {
        let reg = Registry::new(vec![&CARD, &CREEPY_X, &PURP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["T-CRX".into()];
        g.players[0].trash = vec!["BT24-096".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // p1 fields no Lv6+ Digimon and has an empty deck — neither half can do anything.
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
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the gate was offered with nothing the body can do"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT24-096"),
            "the cost was really paid — the copy returned to the deck bottom"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT24-096"),
            "…and left the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // A digivolve into a NON-[Creepymon (X Antibody)] never opens the {Trash} gate (and a copy
    // not in the trash can't react, Q5702).
    #[test]
    fn trash_reactor_gates_on_name() {
        // A plain Lv.5→Lv.6 target that is NOT Creepymon (X Antibody).
        static PLAIN6: CardDef = CardDef {
            number: "T-PL6",
            name: "Plain6mon",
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
        let reg = Registry::new(vec![&CARD, &PURP5, &OPP6, &FILLER, &PLAIN6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["T-PL6".into()];
        g.players[0].trash = vec!["BT24-096".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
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
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&TRASH_GATE)
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_gate,
            "a non-[Creepymon (X Antibody)] digivolve never opens the gate"
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|x| x == "BT24-096"),
            "the copy stayed in the trash"
        );
    }

    // Box coverage: [Security] (effect[2], same body as [Main]) — deletes the opponent's
    // Lv.6+ Digimon.
    #[test]
    fn security_deletes_lv6_target() {
        let reg = Registry::new(vec![&CARD, &OPP6, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        g.players[0].security = vec!["BT24-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opponent Digimon was deleted"
        );
    }
}
