//! BT20-024 Seadramon (X Antibody)（シードラモンX抗体） — Digimon / Blue / Lv.4 / DP 6000 / play 6 / Champion / Data /
//!   [Aquatic]/[X Antibody].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] [Seadramon]: Cost 0
//!         [On Play] [When Digivolving] Return 1 of your opponent's level 3 Digimon to the bottom of
//!           the deck. Then, if [Seadramon] or [X Antibody] is in this Digimon's digivolution cards,
//!           1 of your opponent's Tamers can't suspend until the end of their turn.
//! Inherited: [When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//! Security: (none)
//!
//! Exact source names only (Q1827/Q1829/Q1834); the X-Antibody trait does not qualify.
//! The Japanese effect forbids suspending, not unsuspending.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_024::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt20_024::TAMER_LOCK_PICK;

/// "[Seadramon] or [X Antibody] is in this Digimon's DIGIVOLUTION cards": scan only the UNDER-cards
/// (§4-3-2 — the stack BELOW the active top), so this card's own name on the TOP doesn't
/// self-satisfy. Two BARE brackets ⇒ §2-3-1-2 exact-name on both halves (Q1827/Q1829/Q1834).
fn seadramon_or_xantibody_in_digivolution(ctx: &Ctx, iid: Iid) -> bool {
    name_in_under_cards(
        ctx,
        iid.clone(),
        &crate::card_query::catalog::bt20_024::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        iid,
        &crate::card_query::catalog::bt20_024::NAME_EXACT_2,
    )
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // 1. Return 1 opponent Lv.3 Digimon to the bottom of the deck.
    let bounce_filter = Filter::opponent_digimon().min_level(3).max_level(3);
    if let Some(target) = ctx.pick_digimon_prompt(bounce_filter, false, &BOUNCE_PICK)? {
        ops.push(Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        });
    }
    if ops.is_empty() {
        lock_tamer(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            lock_tamer(ctx, me)
        }))
    }
}

fn lock_tamer(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    if seadramon_or_xantibody_in_digivolution(ctx, me) {
        let opp = 1 - ctx.controller;
        let tamers: Vec<Iid> = ctx
            .game
            .battle(opp)
            .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
            .map(|i| i.iid())
            .collect();
        if !tamers.is_empty()
            && let Some(t) = ctx
                .pick_from_iids_prompt(tamers, 1, 1, &TAMER_LOCK_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Restrict {
                iid: t,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// inherited `[When Attacking][Once Per Turn]`: hand ≤ 7 → ＜Draw 1＞ (else no activation, OPT key kept).
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let hand = ctx.game.hand_len(ctx.controller);
    if hand > 7 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-024",
    name: "シードラモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("シードラモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【アタック時】[ターンに1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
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
                "[On Play] [When Digivolving] Return 1 of your opponent's level 3 Digimon to the bottom of the deck. Then, if [Seadramon] or [X Antibody] is in this Digimon's digivolution cards, 1 of your opponent's Tamers can't suspend until the end of their turn.",
                "【登場時】【進化時】Lv.3の相手のデジモン1体をデッキの下に戻す。その後、このデジモンの進化元に「シードラモン」/「X抗体」があるなら、相手のターン終了まで、相手のテイマー1体はレストできない。",
                "【登場時】【進化時】將對方1隻Lv.3的數碼寶貝放回卡組下面。之後，若此數碼寶貝的進化元中有「海龍獸」/「X抗體」，在對方回合結束前，對方1隻馴獸師無法休息。",
                "【登场时】【进化时】将对方1只Lv.3的数码宝贝放回到其卡组最下方。此后，若此数码宝贝的进化源中存在“海龙兽”/“X抗体”，则直到对方的回合结束为止，对方的1张驯兽师无法转换为休息状态。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEADRAMON: CardDef = CardDef {
        number: "T-SEA",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Lv.3 blue source (NOT named Seadramon, no [X-Antibody]) → the "if" fails.
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plain3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A FALSE POSITIVE under every wrong reading of the gate at once: its name CONTAINS both
    // "Seadramon" and "X Antibody" AND it carries the [X-Antibody] TRAIT — but it is named neither
    // [Seadramon] nor [X Antibody], so §2-3-1-2 (Q1827/Q1829/Q1834) excludes it.
    static SEADRAMON_X: CardDef = CardDef {
        number: "T-SEAX",
        name: "シードラモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // The [X Antibody] Option (BT9-109): NAMED exactly "X Antibody", with no [X-Antibody] trait.
    static X_ANTIBODY: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OPP_LV3: CardDef = CardDef {
        number: "T-OL3",
        name: "OppLv3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-OL4",
        name: "OppLv4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] from a Seadramon (special line, cost 0): bounce the opp Lv.3 (NOT the Lv.4),
    // then lock the opponent's Tamer from suspending.
    #[test]
    fn digivolving_bounces_lv3_and_locks_opp_tamer() {
        let reg = Registry::new(vec![
            &CARD, &SEADRAMON, &OPP_LV3, &OPP_LV4, &OPP_TAMER, &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SEA"])); // Seadramon source
        g.players[0].hand = vec!["BT20-024".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OL3"])); // opp Lv.3 (bounce target)
        g.players[1].battle.push(inst(11, &["T-OL4"])); // opp Lv.4 (not a candidate)
        g.players[1].battle.push(inst(12, &["T-OTAM"])); // opp Tamer (lock target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            // Both the bounce pick and the Tamer-lock pick are `ChooseDigimon` (iid-answered) — route
            // by the offered options: the bounce offers the opp Lv.3 (iid 10), the lock offers the
            // opp Tamer (iid 12).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        !options.contains(&11),
                        "only the Lv.3 offered for the bounce"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&12) => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert_eq!(
                        e.game().players[1].deck.first().map(|card| card.as_str()),
                        Some("T-OL3")
                    );
                    assert!(
                        !crate::collect_modifiers(e.game(), &reg, 12)
                            .contains(&Modifier::Restrict(Restriction::Suspend))
                    );
                    e.answer_choice(Answer::Iids(vec![12]))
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
            "opp Lv.3 returned to deck"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OL3"),
            "to the deck BOTTOM"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 12)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "opp Tamer can't suspend"
        );
    }

    // §2-3-1-2 / Q1827: a source whose name merely CONTAINS the bracket text and which carries the
    // [X-Antibody] TRAIT satisfies NEITHER bracket — the bounce still happens, the Tamer lock doesn't.
    #[test]
    fn lookalike_under_card_skips_the_tamer_lock() {
        let reg = Registry::new(vec![
            &CARD,
            &SEADRAMON_X,
            &OPP_LV3,
            &OPP_LV4,
            &OPP_TAMER,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SEAX"]));
        g.players[0].hand = vec!["BT20-024".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OL3"]));
        g.players[1].battle.push(inst(12, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unconditional bounce still resolved"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 12)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the [X-Antibody] trait / a containing name is not a card NAMED [Seadramon] or \
             [X Antibody] — the Tamer is not locked"
        );
    }

    // The other direction: a card NAMED exactly "X Antibody" (no [X-Antibody] trait) DOES satisfy it.
    #[test]
    fn x_antibody_named_under_card_locks_the_tamer() {
        let reg = Registry::new(vec![
            &CARD,
            &SEADRAMON_X,
            &X_ANTIBODY,
            &OPP_LV3,
            &OPP_TAMER,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XAB", "T-SEAX"]));
        g.players[0].hand = vec!["BT20-024".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OL3"]));
        g.players[1].battle.push(inst(12, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&12) => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert_eq!(
                        e.game().players[1].deck.first().map(|card| card.as_str()),
                        Some("T-OL3")
                    );
                    assert!(
                        !crate::collect_modifiers(e.game(), &reg, 12)
                            .contains(&Modifier::Restrict(Restriction::Suspend))
                    );
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the action ran to completion");
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 12)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the [X Antibody]-NAMED digivolution card satisfies the bracket"
        );
    }

    // box0 [On Play] (same body as box1): bounce the opp Lv.3. No digivolution cards yet (played
    // directly from hand, not digivolved) → the Tamer-lock "if" fails.
    #[test]
    fn on_play_bounces_lv3() {
        let reg = Registry::new(vec![&CARD, &OPP_LV3, &OPP_LV4, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-024".into()];
        g.players[1].battle.push(inst(10, &["T-OL3"]));
        g.players[1].battle.push(inst(11, &["T-OL4"]));
        g.players[1].battle.push(inst(12, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10) && !options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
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
            "opp Lv.3 returned to deck"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 12)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "no digivolution cards ⇒ Tamer NOT locked"
        );
    }

    // box2 inherited [When Attacking][OPT]: hand ≤ 7 → ＜Draw 1＞.
    #[test]
    fn inherited_draws_with_seven_or_fewer_in_hand() {
        let reg = Registry::new(vec![&CARD, &SEADRAMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Seadramon X buried (inherited live) over a Seadramon.
        g.players[0].battle.push(inst(1, &["BT20-024", "T-SEA"]));
        g.players[0].hand = vec!["T-FILL".into(); 7]; // exactly 7 → draws
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().players[0].hand.len(), 8, "7 in hand ⇒ drew 1");
    }

    // Plain Lv.3 source (no [Seadramon] name / [X-Antibody] trait under it): the bounce still happens,
    // but the Tamer is NOT locked (the "if" failed).
    #[test]
    fn no_qualifying_dv_card_no_tamer_lock() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &OPP_LV3, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"])); // a plain Lv.3 blue source
        g.players[0].hand = vec!["BT20-024".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OL3"]));
        g.players[1].battle.push(inst(12, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.3 still bounced"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 12)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "no qualifying digivolution card ⇒ Tamer NOT locked"
        );
    }
}
