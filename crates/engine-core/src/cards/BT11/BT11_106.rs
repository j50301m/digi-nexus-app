//! BT11-106 Cooties Kick（エンガチョキック） — Black Option, play cost 2.
//! Effect: When you would use this card, if you have a black Tamer in play, reduce the cost by 1.
//!         [Main] Until the end of your opponent's turn, 1 of your Digimon with [Numemon], [Sukamon],
//!           [Nanimon], or [Etemon] in its name can't be blocked and gains "[On Deletion] Gain 3
//!           memory."
//! Inherited: (none)
//! Security: [Security] Reveal the top 3 cards of your deck. You may play 1 black Digimon card with a
//!           play cost of 3 or less among them without paying the cost. Trash the rest.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Security]`: reveal top 3, optionally play 1 black Digimon ≤3-cost free, TRASH the rest
//!   (direct owned play before trashing the remaining public cards).

use crate::card_query::catalog::bt11_106 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_106::GRANT_PICK;
use crate::decision::prompt::catalog::bt11_106::SEC_PLAY_GATE;

/// "with [Numemon], [Sukamon], [Nanimon], or [Etemon] in its name" — the instance-aware
/// single-source name read (so a Digimon CHANGED into [Sukamon] by M1's `Op::OverrideCardInfo`,
/// Q2080, also qualifies). The Digimon TYPE guard rides on `Filter::your_digimon()` at the call site.
fn poop_family_iid(ctx: &Ctx, iid: Iid) -> bool {
    ctx.matches_name(&iid, &query::NAME_CONTAINS_NUMEMON)
        || ctx.matches_name(&iid, &query::NAME_CONTAINS_SUKAMON)
        || ctx.matches_name(&iid, &query::NAME_CONTAINS_NANIMON)
        || ctx.matches_name(&iid, &query::NAME_CONTAINS_ETEMON)
}

/// "a black Digimon card with a play cost of 3 or less".
fn black_digimon_le3(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.printed_colors().contains(&Color::Black) && d.is_play_cost_at_most(3)
}

/// `play_cost_mods`: −1 while the controller has a black Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Black))
    });
    if has { 1 } else { 0 }
}

fn main_cooties(ctx: &Ctx) -> RunResult {
    // Pick 1 of your [Numemon]/[Sukamon]/[Nanimon]/[Etemon]-name Digimon.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| poop_family_iid(ctx, iid.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &GRANT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        // (a) can't be blocked.
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::Unblockable,
            duration: dur.clone(),
        },
        // (b) gains "[On Deletion] Gain 3 memory" (effect[2]).
        Op::GrantEffect {
            targets: vec![iid],
            source: "BT11-106".to_string(),
            effect_idx: 2,
            expires: dur,
        },
    ]))
}

fn security_reveal_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let play_offset = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        black_digimon_le3,
                        0,
                        1,
                        &SEC_PLAY_GATE,
                    ),
                )?
                .first()
                .copied();
            let mut ops = Vec::new();
            if let Some(offset) = play_offset {
                ops.push(Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// effect[2] GRANTED `[On Deletion]`: Gain 3 memory. The grant runs with `controller` = the
/// recipient's owner (your own Digimon), so the controller gains the memory.
fn granted_on_deletion_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 3,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-106",
    name: "エンガチョキック",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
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
                "[Main] Until the end of your opponent's turn, 1 of your Digimon with [Numemon], [Sukamon], [Nanimon], or [Etemon] in its name can't be blocked and gains \"[On Deletion] Gain 3 memory.\"",
                "【メイン】次の相手のターン終了まで、名称に「ヌメモン」か「スカモン」か「ナニモン」か「エテモン」を含む自分のデジモン1体はブロックされず、「【消滅時】メモリー+3。」の効果を得る。",
                "【主要】在下一個對方回合結束前，我方1隻名稱包含「鼻涕獸」或「大便獸」或「亞伯獸」或「悟空獸」的數碼寶貝不會遭到格擋，獲得「【消滅時】記憶體+3。」的效果。",
                "【主要】直到下个对方的回合结束为止，我方1只名称中包含“鼻涕兽”或“大便兽”或“什么兽”或“猿猴兽”的数码宝贝不会被阻挡，并获得“【消灭时】内存值+3。”效果。",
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
                "[Security] Reveal the top 3 cards of your deck. You may play 1 black Digimon card with a play cost of 3 or less among them without paying the cost. Trash the rest.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中の黒の登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【安全區】從我方卡組最上面翻開3張卡片。其中1張黑色登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
                "【安防】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于3的黑色数码宝贝卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 3 memory.",
                "【消滅時】メモリー+3。",
                "【消滅時】記憶體+3。",
                "【消灭时】内存值+3。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_cooties(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_reveal_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Black Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    static NUMEMON: CardDef = CardDef {
        number: "T-NUME",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLK_LE3: CardDef = CardDef {
        number: "T-BL3",
        name: "BlackLow",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLK_BIG: CardDef = CardDef {
        number: "T-BB",
        name: "BlackBig",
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn cost_reduced_with_black_tamer() {
        let reg = Registry::new(vec![&CARD, &BLK_TAMER]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, "T-BT"));
        assert_eq!(reduction(&g), 1);
    }

    // [Main]: grant a Numemon Unblockable + the [On Deletion] gain-3-memory; only the family is eligible.
    #[test]
    fn main_grants_unblockable_and_on_deletion() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &PLAIN]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-106".into()];
        g.players[0].battle.push(inst(1, "T-NUME")); // family + §4-22 colour
        g.players[0].battle.push(inst(2, "T-PLN")); // not the family → NOT eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&1) && !options.contains(&2),
                        "only the [Numemon] family is eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let nume = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        // Unblockable restriction granted.
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unblockable)),
            "granted Unblockable"
        );
        // The [On Deletion] grant is installed.
        assert!(
            nume.installed()
                .iter()
                .any(|i| i.source == "BT11-106" && i.effect_idx == 2),
            "granted [On Deletion] gain-3-memory installed"
        );
    }

    // effect[2]: when the granted Digimon is deleted, the controller gains 3 memory.
    #[test]
    fn granted_on_deletion_gains_three_memory() {
        let mut g = game();
        g.memory = 0;
        let mut nume = inst(1, "T-NUME");
        nume.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT11-106".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[0].battle.push(nume);
        let before = crate::memory_from(&g, 0);
        // Delete it via a tiny driver effect (a friendly [Main] that deletes iid 1).
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
        let reg2 = Registry::new(vec![&CARD, &NUMEMON, &KILLER]);
        g.players[0].battle.push(inst(2, "T-KILL"));
        let mut e = Engine::new(g, &reg2);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Numemon was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            3,
            "[On Deletion] granted +3 memory"
        );
    }

    // [Security]: reveal 3, play a black ≤3-cost Digimon free, TRASH the rest.
    #[test]
    fn security_plays_black_le3_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &BLK_LE3, &BLK_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-FILL")); // p1 attacker
        // reveal top 3 (tail = top): BLK_LE3 (o0, playable), BLK_BIG (o1, cost 11 not playable), FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-BB".into(), "T-BL3".into()];
        g.players[0].security = vec!["BT11-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // play pick: choose the only playable (BLK_LE3 = index 0).
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options.iter().position(|c| c == "T-BL3").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BL3")),
            "the black ≤3-cost Digimon was played free"
        );
        // The rest (BLK_BIG + FILLER) were TRASHED (not deck bottom).
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BB"),
            "BLK_BIG trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "FILLER trashed"
        );
        assert!(c.players[0].deck.is_empty(), "the 3 revealed left the deck");
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real `UseOption` — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_TAMER: CardDef = CardDef {
            number: "T-CTAM",
            name: "Cost Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COST_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-106".into()];
        // Also the §4-22 colour source. No other card is on either board, so the `[Main]` effect
        // finds no target and the only thing this test can be measuring is the cost.
        g.players[0].battle.push(inst(1, "T-CTAM"));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (2 - 1), "printed 2 − 1 paid");
    }
    // Regression: "a black Tamer in play" is the Tamer's CURRENT colour. A
    // printed-white Tamer an effect made black (§2-2 gained colour, Q1728) IS a black Tamer, so
    // the use cost drops by 1 — asserted on memory after a real `UseOption`. (The printed read
    // answered "white" and charged the full 2.)
    #[test]
    fn use_cost_is_reduced_by_a_tamer_that_is_black_only_by_effect() {
        static OFF_TAMER: CardDef = CardDef {
            number: "T-OTAM",
            name: "Off-colour Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OFF_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-106".into()];
        // The recoloured Tamer is also the §4-22 colour source (the Use gate reads effective
        // colours), so the only thing this test can be measuring is the card's own reduction.
        let mut tamer = inst(1, "T-OTAM");
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Black),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            10 - (2 - 1),
            "the Tamer is black NOW ⇒ printed 2 − 1 paid"
        );
    }
    #[test]
    fn declining_security_play_still_reveals_and_trashes_all_three() {
        let reg = Registry::new(vec![&CARD, &BLK_LE3, &BLK_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-FILL"));
        g.players[0].security = vec!["BT11-106".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-BB".into(), "T-BL3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ));
        assert!(
            e.game().players[0].deck.is_empty(),
            "the reveal precedes the optional play"
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(Vec::new())),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].battle.is_empty());
        assert!(c.players[0].deck.is_empty());
        for number in ["T-FILL", "T-BB", "T-BL3"] {
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .filter(|card| card.as_str() == number)
                    .count(),
                1
            );
        }
        assert!(
            e.events().iter().any(
                |event| matches!(event, ClientEvent::Revealed { cards, .. } if cards.len() == 3)
            )
        );
    }
}
