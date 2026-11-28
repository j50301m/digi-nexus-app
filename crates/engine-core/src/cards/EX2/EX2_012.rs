//! EX2-012 Megidramon（メギドラモン） — Digimon / Red·Purple / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Evil Dragon]/[Four Great Dragons].
//! Digivolve: Red/Purple Lv.5: Cost 5 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   (Rule) Name: Also treated as [ChaosGallantmon].
//!   [When Digivolving] Delete 1 of your opponent's Digimon with 10000 DP or less. If no Digimon was
//!     deleted by this effect, trash the top 5 cards of both players' decks.
//!   [On Deletion] You may play 1 [Guilmon] and 1 [Takato Matsuki] from your hand and/or trash
//!     without paying their memory costs.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3298 — "no Digimon was deleted by this effect" = the opponent had no ≤10000 target, OR the
//!           chosen target couldn't be deleted; then run the "trash top 5 of both decks" part.
//!   Q3299 — with a valid ≤10000 target you MUST choose it (you can't decline to trigger the mill).
//!   Q3300/Q3302 — you MAY target a delete-immune ≤10000 Digimon; if it survives, the mill still runs.
//!   Q3303 — the (Rule) always treats this card as also having the [ChaosGallantmon] name.

use crate::card_query::catalog::ex2_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_012::DIGIVOLVE_DELETE_PROMPT;
use crate::decision::prompt::catalog::ex2_012::PLAY_GUILMON_GATE;
use crate::decision::prompt::catalog::ex2_012::PLAY_TAKATO_GATE;

fn is_guilmon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_GUILMON.matches(&d)
}
fn is_takato(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_2.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(10000_i32).plus(ctx.dp_deletion_cap_bonus());
    // A valid ≤cap target → MANDATORY pick (Q3299).
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(cap),
        false,
        &DIGIVOLVE_DELETE_PROMPT,
    )?;
    let p = ctx.controller;
    // "If no Digimon was deleted by this effect" (Q3298 / Q3302) → trash top 5 of BOTH decks.
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![
            Op::TrashTopDeck { player: p, n: 5 },
            Op::TrashTopDeck {
                player: 1 - p,
                n: 5,
            },
        ]))
    })
}

fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    let zones = &[Zone::Hand, Zone::Trash];
    let mut ops: Vec<Op> = Vec::new();
    if let Outcome::Sequence(o) =
        play_one_card_from_zones_gated(ctx, zones, is_guilmon, &PLAY_GUILMON_GATE)?
    {
        ops.extend(o);
    }
    if let Outcome::Sequence(o) =
        play_one_card_from_zones_gated(ctx, zones, is_takato, &PLAY_TAKATO_GATE)?
    {
        ops.extend(o);
    }
    // Both picks index the SAME pre-op zones (the first play isn't applied until the run's ops
    // resolve), so applying them in pick order would shift a later same-zone index. Removing the
    // HIGHER source index first keeps the lower valid — and cross-zone order is independent — so
    // sort the play ops by `index` descending (ST6-16 high→low idiom).
    ops.sort_by_key(|op| match op {
        Op::PlayCardFromZone { index, .. } => std::cmp::Reverse(*index),
        _ => std::cmp::Reverse(usize::MAX),
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-012",
    name: "メギドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::EVIL_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    also_named: &["カオスデュークモン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with 10000 DP or less. If no Digimon was deleted by this effect, trash the top 5 cards of both players' decks.",
                "【進化時】DP10000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、お互いのデッキの上から5枚破棄する。",
                "【進化時】消滅對方1隻DP值10000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，雙方從卡組最上面廢除5張卡片。",
                "【进化时】消灭对方1只DP不高于10000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，丢弃双方卡组最上方的5张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Guilmon] and 1 [Takato Matsuki] from your hand and/or trash without paying their memory costs.",
                "【消滅時】自分の手札かトラッシュから、「ギルモン」と「松田啓人」1枚ずつをコストを支払わずに登場できる。",
                "【消滅時】從我方的手牌或廢卡區中，「基爾獸」和「松田啟人」各1張不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌或废弃区中，不支付费用登场1张“基尔兽”和1张“松田启人”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static DP10000: CardDef = CardDef {
        number: "T-10K",
        name: "Tenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static DP13000: CardDef = CardDef {
        number: "T-13K",
        name: "Thirteenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn also_named_chaosgallantmon() {
        assert!(
            crate::test_name_is(&CARD, "カオスデュークモン"),
            "(Rule) alias"
        );
        assert!(
            crate::test_name_is(&CARD, "メギドラモン"),
            "printed name still matches"
        );
    }

    // [When Digivolving] with a valid ≤10000 target → delete it, decks untouched.
    #[test]
    fn digivolve_deletes_valid_target_no_mill() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &DP10000, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX2-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 8]; // §8-1-3 draw + would-be mill source
        g.players[1].battle.push(inst(10, &["T-10K"]));
        g.players[1].deck = vec!["T-FILL".into(); 8];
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤10000 target deleted"
        );
        // No mill ran: your own deck is untouched (a mill would trash your top 5), and the
        // opponent's trash holds only the deleted Digimon's card — not 5 milled cards.
        assert!(
            c.players[0].trash.is_empty(),
            "no self-mill when a Digimon was deleted"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-10K".to_string()],
            "only the deleted card is in the trash"
        );
    }

    // [When Digivolving] with NO valid target (opponent's only Digimon is 13000) → trash top 5 of BOTH decks.
    #[test]
    fn digivolve_no_target_mills_both_decks() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &DP13000, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX2-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 8];
        g.players[1].battle.push(inst(10, &["T-13K"]));
        g.players[1].deck = vec!["T-FILL".into(); 8];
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
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "13000 not deletable"
        );
        assert_eq!(c.players[1].trash.len(), 5, "opponent's top 5 milled");
        assert_eq!(c.players[0].trash.len(), 5, "your own top 5 milled");
    }

    // (Q3300 / Q3302): the only ≤10000 target can't be deleted by effects — the pick is
    // still mandatory (Q3299), the deletion is prevented, and "no Digimon was deleted by this
    // effect" is read from the applied report ⇒ both players trash their top 5.
    #[test]
    fn digivolve_mills_both_decks_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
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
        let reg = Registry::new(vec![&CARD, &SOURCE, &IMMUNE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX2-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 8];
        g.players[1].battle.push(inst(10, &["T-IMM"])); // 10000 ⇒ eligible, but immune
        g.players[1].deck = vec!["T-FILL".into(); 8];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    saw_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_pick,
            "the delete pick is mandatory even though the target is immune"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[1].trash.len(),
            5,
            "Q3302: nothing was deleted by this effect ⇒ opponent's top 5 milled"
        );
        assert_eq!(c.players[0].trash.len(), 5, "your own top 5 milled");
    }

    // [On Deletion]: a lost battle deletes Megidramon → its owner may free-play a [Guilmon] from hand.
    #[test]
    fn on_deletion_free_plays_guilmon() {
        static GUILMON: CardDef = CardDef {
            number: "T-GUIL",
            name: "ギルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static BIG_ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GUILMON, &BIG_ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's Megidramon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // on p1's side so the turn doesn't end on the attack
        g.next_iid = 30;
        // p0's Megidramon (13000), suspended so it can be the attack target.
        g.players[0].battle.push(inst(1, &["EX2-012"]));
        if let Some(m) = g.players[0].battle.get_mut(0) {
            m.suspended = true;
        }
        g.players[0].hand = vec!["T-GUIL".into()];
        g.players[1].battle.push(inst(2, &["T-ATK"])); // 15000 unsuspended attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The Guilmon card pick (mandatory once the gate is accepted).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The "play 1 [Guilmon]?" yes/no gate → yes.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Megidramon deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GUIL")),
            "[On Deletion] free-played the [Guilmon] from hand"
        );
    }
}
