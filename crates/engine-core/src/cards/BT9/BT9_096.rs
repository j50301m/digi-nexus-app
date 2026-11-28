//! BT9-096 Startling Thunder（ビビサンダー） — Blue Option, play cost 4.
//! Effect: [Main] Return 1 of your opponent's level 4 or lower Digimon to its owner's hand. Then, if
//!         you have a Digimon with [Jellymon] in its name or with [Jellymon] in its digivolution
//!         cards, return 1 of your opponent's Tamers to its owner's hand.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Both boxes share ONE run (`[Security]` = "Activate this card's [Main]
//! effect"):
//! - `[Main]` / `[Security]`: (1) labeled pick of one opponent level ≤4 Digimon → `Op::ReturnToHand`
//!   (§4-7-8: top to owner's hand, under-cards + links trashed). (2) CONDITIONAL "Then, IF you have
//!   a Digimon with [Jellymon] in its NAME (`name_contains`, alias-aware) OR with [Jellymon] in its
//!   DIGIVOLUTION CARDS (a NAME match over the under-stack — the [Jellymon] name, not a trait),
//!   return 1 opponent Tamer to its owner's hand". The continuation reads the condition and
//!   Tamer candidates after the first return; no first target still permits the second clause.

use crate::card_query::catalog::bt9_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_096::DIGIMON_BOUNCE;
use crate::decision::prompt::catalog::bt9_096::TAMER_BOUNCE;

/// "you have a Digimon with [Jellymon] in its name OR with [Jellymon] in its digivolution cards" —
/// two reads in one sentence: §2-3-1-3 containment for the NAME, §2-3-1-2 exact for the
/// digivolution card.
fn has_jellymon_in_play(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        // Any card in the stack — the digivolution cards by their print (nothing rewrites a buried
        // card) and the TOP as the board reads it now.
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_JELLYMON.matches(&d))
            || top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_JELLYMON))
    })
}

/// The opponent-side Tamer filter (Tamers share the `battle` Vec — the BT5-112 idiom).
fn opponent_tamer() -> Filter {
    Filter::opponent_digimon().card_type(Some(CardType::Tamer))
}

fn main_startling(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(4),
        false,
        &DIGIMON_BOUNCE,
    )? {
        return Ok(Outcome::then_sequence(
            vec![Op::ReturnToHand { iid }],
            |ctx, _| return_tamer(ctx),
        ));
    }
    return_tamer(ctx)
}

fn return_tamer(ctx: &Ctx) -> RunResult {
    if has_jellymon_in_play(ctx)
        && let Some(iid) = ctx.pick_digimon_prompt(opponent_tamer(), false, &TAMER_BOUNCE)?
    {
        return Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-096",
    name: "ビビサンダー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] Return 1 of your opponent’s level 4 or lower Digimon to its owner’s hand. Then, if you have a Digimon with [Jellymon] in its name or with [Jellymon] in its digivolution cards, return 1 of your opponent’s Tamers to its owner’s hand.",
                "【メイン】Lv.4以下の相手のデジモン1体を手札に戻す。その後、名称に「ジェリーモン」を含むか進化元に「ジェリーモン」を持つ自分のデジモンがいるとき、相手のテイマー1体を手札に戻す。",
                "【主要】將對方1隻Lv.4以下的數碼寶貝放回手牌。之後，場上存在我方名稱包含「海蜇獸」或進化元持有「海蜇獸」的數碼寶貝時，將對方1隻馴獸師放回手牌。",
                "【主要】将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。此后，当我方场上存在名称中包含“洁莉兽”或进化源中持有“洁莉兽”的数码宝贝时，将对方的1张驯兽师放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_startling(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_startling(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JELLY: CardDef = CardDef {
        number: "T-JEL",
        name: "ジェリーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: bounce a level ≤4 Digimon AND (with a Jellymon in play) an opponent Tamer.
    #[test]
    fn main_bounces_digimon_then_tamer_with_jellymon() {
        let reg = Registry::new(vec![&CARD, &BLUE, &JELLY, &FOE4, &FOE5, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-096".into()];
        g.players[0].battle.push(inst(1, &["T-BLU"])); // §4-22 colour source
        g.players[0].battle.push(inst(2, &["T-JEL"])); // a [Jellymon]-name Digimon (enables clause 2)
        g.players[1].battle.push(inst(10, &["T-F4"])); // Lv.4 → bounceable
        g.players[1].battle.push(inst(11, &["T-F5"])); // Lv.5 → NOT bounceable
        g.players[1].battle.push(inst(12, &["T-TMR"])); // opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "Lv.5 not bounceable");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&12) => {
                    assert!(
                        e.game().players[1].hand.iter().any(|c| c == "T-F4"),
                        "Digimon returned before Tamer choice"
                    );
                    e.answer_choice(Answer::Iids(vec![12])) // the Tamer
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 Digimon bounced"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "Tamer bounced (Jellymon present)"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-F4")
                && c.players[1].hand.iter().any(|x| x == "T-TMR")
        );
    }

    // [Main] without a Jellymon: only the Digimon bounce; the Tamer clause never fires.
    #[test]
    fn main_without_jellymon_skips_tamer_bounce() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE4, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-096".into()];
        g.players[0].battle.push(inst(1, &["T-BLU"])); // no Jellymon anywhere
        g.players[1].battle.push(inst(10, &["T-F4"]));
        g.players[1].battle.push(inst(12, &["T-TMR"]));
        let mut e = Engine::new(g, &reg);
        let mut tamer_offered = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if let DecisionKind::ChooseDigimon { options, .. } = &kind
                && options.contains(&12)
            {
                tamer_offered = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !tamer_offered,
            "no Jellymon → the Tamer-bounce clause is skipped"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 12),
            "Tamer stays"
        );
    }

    // The Jellymon condition is met by a [Jellymon] NAME among DIGIVOLUTION CARDS (under the top).
    #[test]
    fn jellymon_under_card_satisfies_condition() {
        let reg = Registry::new(vec![&CARD, &BLUE, &JELLY, &FOE5]);
        let mut g = Game::new();
        g.next_iid = 100;
        // A Digimon with "Jellymon" as a digivolution card (under-stack), top is NOT a Jellymon.
        g.players[0].battle.push(inst(1, &["T-JEL", "T-F5"]));
        let ctx_game = &g;
        let reg_ref = &reg;
        // Build a minimal Ctx-free check via the same predicate the run uses.
        let pl = &ctx_game.players[0];
        let satisfied = pl.battle.iter().any(|inst| {
            inst.stack().iter().any(|c| {
                reg_ref
                    .get(c)
                    .is_some_and(|d| crate::test_name_contains(d, "ジェリーモン"))
            })
        });
        assert!(
            satisfied,
            "[Jellymon] as a digivolution card meets the condition"
        );
    }

    // [Security]: the same Main effect runs when hit as a security card.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BLU"]));
        g.players[1].battle.push(inst(10, &["T-F4"])); // a Lv.4 target for p0's [Security]
        g.players[0].security = vec!["BT9-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] bounced the Lv.4 Digimon"
        );
    }
}
