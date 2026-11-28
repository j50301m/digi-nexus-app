//! EX8-026 MetalSeadramon ACE（メタルシードラモンACE） — Digimon / Blue・Black / Lv.6 / DP 12000 / play 7 / Mega / Data /
//!   [Cyborg]/[Deep Savers].
//! Digivolve (standard): Blue・Black Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[DS] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!     the cost.)
//!   [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, return 1 of
//!     their play cost 7 or lower Digimon to the bottom of the deck.
//!   [All Turns] While you have 1 or more memory, none of your opponent's Digimon can suspend.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q3892 — "1 or more memory" means the memory gauge is at 1 or further to the LEFT on your side.
//!   Q3893 — the `[All Turns]` aura activates the INSTANT you have 1+ memory: memory-gated & live, not
//!           a fired trigger. So an opponent Digimon that would suspend to attack simply can't while
//!           you hold memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_026::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex8_026::RETURN_PICK;

/// `Scope::OpponentInstanceMatching` predicate: a field Digimon (an opponent Tamer counting as a
/// field Digimon is harmless — the aura restricts suspending, which Tamers never do).
fn opp_field_digimon(def: &FieldCard<'_>, _inst: CardInstanceRead<'_>) -> bool {
    def.is_digimon()
}

/// persistent[0] grant: while THIS controller has 1+ memory (Q3892), the recipient (an opponent
/// field Digimon, per the scope) can't suspend. Reads only static `game.memory` → recursion-safe.
fn cant_suspend_while_memory_condition(pctx: &PersistentCtx) -> bool {
    memory_from(pctx.game, pctx.controller) >= 1
}

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX8-026");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 1＞ 1 opponent Digimon, then return 1 of their
/// play-cost-≤7 Digimon to the deck bottom.
fn de_dedigivolve_then_return(ctx: &Ctx) -> RunResult {
    let dedigivolve = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
        .map(|iid| Op::DeDigivolve { iid, max: 1 });
    match dedigivolve {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _applied| {
            return_low_cost_to_bottom(ctx)
        })),
        None => return_low_cost_to_bottom(ctx),
    }
}

fn return_low_cost_to_bottom(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(7),
        false,
        &RETURN_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid,
            top: false,
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX8-026",
    name: "メタルシードラモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual-colour = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DS] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DS],
    rule_traits: &["水棲型"],
    also_named: &["メタルシードラモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, return 1 of their play cost 7 or lower Digimon to the bottom of the deck.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。その後、登場コスト7以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。之後，將對方1隻登場消耗值7以下的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。此后，将对方1只登场费用不高于7的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_dedigivolve_then_return(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| de_dedigivolve_then_return(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(opp_field_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: cant_suspend_while_memory_condition,
            grants: &[Modifier::Restrict(Restriction::Suspend)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A high play-cost opponent Digimon (cost 8) — NOT a return target.
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OPPH",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 [DS] source MetalSeadramon ACE can digivolve onto via the [DS]-trait special-dv line.
    static DS5: CardDef = CardDef {
        number: "T-DS5",
        name: "Ds5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: ＜De-Digivolve 1＞ 1 opponent Digimon, then return 1 of their play-cost-≤7 Digimon.
    // Revert-proof: the cost-8 opponent Digimon is NOT a legal return target (max_play_cost(7)).
    #[test]
    fn de_digivolves_then_returns_low_cost_only() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_HIGH, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-026"]));
        // Opponent low-cost Digimon with a dv card (De-Digivolve target + return target).
        g.players[1].battle.push(inst(2, &["T-U", "T-OPP"]));
        // Opponent high-cost (8) Digimon — a valid De-Digivolve target but NOT a return target.
        g.players[1].battle.push(inst(3, &["T-U", "T-OPPH"]));
        // De-Digivolve iid 3 (the high one), then the ONLY legal return is iid 2 (cost 6 ≤ 7).
        let answers = [Answer::Iids(vec![3]), Answer::Iids(vec![2])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-026".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match de_dedigivolve_then_return(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(&(o), crate::OpData::DeDigivolve {
                            iid: expected_instance_0,
                            max: 1
                        } if expected_instance_0.eq(&ctx.game.test_reference(3)))),
                    "＜De-Digivolve 1＞ the chosen opponent Digimon, got {ops:?}"
                );
            }
            other => panic!("expected De-Digivolve then return, got {other:?}"),
        }
    }

    // Box coverage: effect[1] `[On Play]` driven through `Engine` — the sibling above
    // builds a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn on_play_through_engine_dedigivolves_then_returns() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_HIGH, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // play cost 7 → 3 left
        g.next_iid = 40;
        g.players[0].hand = vec!["EX8-026".into()];
        g.players[1].battle.push(inst(2, &["T-U", "T-OPP"])); // cost 6 → the only return target
        g.players[1].battle.push(inst(3, &["T-U", "T-OPPH"])); // cost 8 → De-Digivolve target only
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DEDIGIVOLVE_PICK.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![3])),
            StepResult::AwaitDecision
        );
        let return_pick = e.decision().expect("fresh return pick");
        assert_eq!(return_pick.prompt.label.as_ref(), Some(RETURN_PICK.text()));
        assert!(
            matches!(&return_pick.kind, DecisionKind::ChooseDigimon { options, .. } if options.contains(&3)),
            "the De-Digivolved cost-8 stack is now cost 4 and selectable"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the freshly cost-4 Digimon returned to the deck bottom"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 2));
        assert_eq!(c.memory, 10 - 7, "the play cost was paid");
    }

    // Box coverage: effect[0], the `{Hand}[Counter]` ＜Blast Digivolve＞ — the counter
    // window opens while the OPPONENT attacks, and the source digivolves into this card for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &OPP_HIGH, &UNDER, &DS5]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -10; // p0-axis: memory sits on the turn player's side (§16-16)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DS5"])); // the blast source (Blue Lv.5)
        let mut victim = inst(4, &["T-U"]);
        victim.suspended = true; // §11-2-6: the attack target
        g.players[0].battle.push(victim);
        g.players[0].hand = vec!["EX8-026".into()];
        // A single-card, play-cost-8 attacker: nothing for ＜De-Digivolve＞ to peel and not a
        // ≤7 return target. The peel half still ASKS — §16-12 names no eligibility, so
        // the target is offered and marked inert rather than hidden — and answering it changes
        // nothing; the ≤7 return half really has no candidate and asks nothing.
        g.players[1].battle.push(inst(10, &["T-OPPH"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(4),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
            panic!("expected the printed digivolution conditions");
        };
        let selected = labels
            .iter()
            .position(|label| label.en.contains("[DS]"))
            .expect("the original trait condition is offered");
        assert_eq!(
            e.answer_choice(Answer::Number(selected as i32)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX8-026"),
            "blast-digivolved onto the source"
        );
        assert!(c.players[0].hand.is_empty(), "the card left the hand");
        assert_eq!(c.memory, -10, "＜Blast Digivolve＞ pays no cost");
    }

    // [All Turns] memory-gated aura: while the controller has 1+ memory, an opponent Digimon can't
    // suspend; at 0 memory it's free. Revert-proof for the `>= 1` gate + the scope.
    #[test]
    fn opponent_cant_suspend_only_while_you_have_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // any turn — the aura is [All Turns]
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-026"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        // p0 has +2 memory (p0-signed, so memory_from(p0) = 2 >= 1) → opponent locked.
        g.memory = 2;
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "opponent Digimon can't suspend while you hold 1+ memory"
        );
        // Memory swings to the opponent's side (memory_from(p0) = -3 < 1) → the aura is off.
        g.memory = -3;
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "aura off when you have no memory"
        );
    }

    // The aura is OPPONENT-scoped: your OWN Digimon is never locked, even with memory.
    #[test]
    fn own_digimon_never_locked() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX8-026"]));
        g.players[0].battle.push(inst(2, &["T-OPP"])); // your OTHER Digimon
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "your own Digimon is not restricted (opponent-scoped aura)"
        );
    }

    // ENGINE-DRIVEN (proves the `When::WhenDigivolving` binding, not just the handler fn): digivolve
    // MetalSeadramon ACE onto a Lv.5 [DS] source via the special-dv trait line, and confirm the real
    // trigger sweep fires `de_dedigivolve_then_return` in the committed game — the ＜De-Digivolve 1＞
    // shrinks the high-cost opponent's stack and the play-cost-≤7 opponent is returned to the deck
    // bottom (off the field). Deleting effect[2]'s `When::WhenDigivolving` entry fails this test.
    #[test]
    fn engine_digivolve_de_digivolves_then_returns() {
        let reg = Registry::new(vec![&CARD, &DS5, &OPP, &OPP_HIGH, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DS5"])); // the Lv.5 [DS] dv source
        g.players[0].hand = vec!["EX8-026".into()];
        // Opponent low-cost Digimon (cost 6 ≤ 7) — the preserved return control target.
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        // Opponent high-cost (8) Digimon WITH a dv card — it becomes cost 4 after ＜De-Digivolve＞.
        g.players[1].battle.push(inst(3, &["T-U", "T-OPPH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&DEDIGIVOLVE_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&RETURN_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-026")),
            "MetalSeadramon ACE digivolved onto the source"
        );
        // iid 3 was ＜De-Digivolve 1＞'d: the top digivolution card ("T-OPPH") is removed, leaving the
        // base ("T-U") as the new top → its stack shrank from 2 cards to 1.
        let de = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("iid 3 still on field");
        assert_eq!(
            de.stack(),
            vec!["T-U".to_string()],
            "＜De-Digivolve 1＞ removed the top digivolution card, leaving the base"
        );
        // iid 2 (cost 6 ≤ 7) was returned to the deck bottom → off the field.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the play-cost-≤7 opponent Digimon was returned to the deck bottom"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OPP"),
            "the returned Digimon's card is on the bottom of the opponent's deck"
        );
    }
}
