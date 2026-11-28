//! EX2-045 Calumon（クルモン） — Digimon / White / Lv.— / DP 1000 / play cost 3.
//! Effect: When you would play this card from your hand, reduce its play cost by 2 if you have
//!         [Guilmon], [Terriermon], [Renamon], or [Impmon] in play.
//!         [Your Turn] This Digimon can't attack.
//!         [Your Turn] When one of your Digimon digivolves, you may suspend this Digimon to
//!         ＜Draw 1＞ (Draw 1 card from your deck), gain 1 memory, and have 1 of your Digimon get
//!         +3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory, ＜Draw 1＞ …, and have 1 of your Digimon get +3000 DP"; official reordered the clause to
//! fix the processing order (§15-1-2: a single effect resolves in the ORDER WRITTEN, so the
//! printed order IS the resolution order, not typography), so the Effect above quotes the CURRENT
//! text — `storage/cards.jsonl` still holds the old print. Only the memory/draw pair moved — the
//! 2026-04-17 revision reorders those two and leaves the +3000 DP tail in its printed place
//! (last).

use crate::card_query::catalog::ex2_045 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_045::BUFF_PICK;
use crate::decision::prompt::catalog::ex2_045::SUSPEND_GATE;

/// "[Guilmon], [Terriermon], [Renamon], or [Impmon]" — a bracket-name reference (§2-3-1 exact,
/// alias-aware via `name_is`), restricted to a field Digimon.
fn is_named_partner(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_name(&query::PRINTED_1)
            || d.matches_name(&query::PRINTED_2)
            || d.matches_name(&query::PRINTED_3)
            || d.matches_name(&query::PRINTED_4))
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4/-5: withholding the offer from a source that cannot suspend is a UX choice, not the
        // rule; §15-7-2 is what the `Paid` shape below answers.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::then_sequence(
                vec![
                    Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    },
                    Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ],
                |ctx, _| {
                    // The DP target is chosen after Draw and Memory resolve.
                    let Some(target) =
                        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid: target,
                        delta: 3000,
                        duration: Duration::ThisTurn,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-045",
    name: "クルモン",
    card_type: CardType::Digimon,
    form: Form::Unknown,
    attribute: Attribute::Unknown,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::White],
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    play_cost_mods: &[PlayCostMod {
        // −2 while you have [Guilmon]/[Terriermon]/[Renamon]/[Impmon] in play.
        reduction: |ctx| {
            if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
                is_named_partner(d)
            }) {
                2
            } else {
                0
            }
        },
    }],
    persistent: &[Persistent {
        // [Your Turn] This Digimon can't attack.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Attack)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When one of your Digimon digivolves, you may suspend this Digimon to gain 1 memory, ＜Draw 1＞ (Draw 1 card from your deck), and have 1 of your Digimon get +3000 DP for the turn.",
            "【自分のターン】自分のデジモンが進化したとき、このデジモンをレストさせることで、メモリー+1、≪1ドロー≫（自分のデッキからカードを1枚引く）し、このターンの間、自分のデジモン1体をDP+3000。",
            "【我方回合】我方數碼寶貝進化時，使此數碼寶貝休息，記憶體+1，並《1抽》（從我方的卡組中抽取1張卡片），在這個回合，我方1隻數碼寶貝的DP值+3000。",
            "【我方的回合】当我方的数码宝贝进化时，可将此数码宝贝转换为休息状态，并使内存值+1，《抽1张卡》（从我方的卡组上方抽取1张卡牌），且本回合中，我方1只数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenYouDigivolve,
        StagedEffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_YOU_DIGIVOLVE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Lv.4 that can digivolve from Guilmon (Lv.3) — the box3 digivolve trigger source.
    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A locker: while its controller has it in play, EVERY one of the opponent's Digimon carries
    // §15-1-3 "can't suspend" — the EX12-035 MetalGarurumon box2 shape, simplified to always-on.
    static SUSPEND_LOCK: CardDef = CardDef {
        number: "T-LOCK",
        name: "Lockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|_, _| true),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Restrict(Restriction::Suspend)]
            }),
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g
    }

    // A white Option: playable only while its controller has a white card in play (§4-22).
    static WHITE_OPTION: CardDef = CardDef {
        number: "T-WOPT",
        name: "Whitemon's Gift",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };

    // Calumon was authored colourless because the `_P2` face leaves the colour cell blank; the card
    // is white. A card with no colour is no colour source, so it could not pay the §4-22 colour
    // requirement of the white cards it is played alongside. Set `colors` back to `&[]` to fail.
    #[test]
    fn calumon_is_a_white_colour_source() {
        let reg = Registry::new(vec![&CARD, &WHITE_OPTION]);
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX2-045"]));
        g.players[0].hand = vec!["T-WOPT".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                }),
            "Calumon satisfies a white Option's §4-22 colour requirement"
        );
    }

    // box1: play cost 3 − 2 = 1 when you control a [Guilmon].
    #[test]
    fn play_cost_reduced_with_named_partner() {
        let reg = Registry::new(vec![&CARD, &GUILMON]);
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-GUIL"]));
        g.players[0].hand = vec!["EX2-045".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2, "3 − 1 paid = 2"); // 3 − (3−2)
    }

    // box1: no named partner → full cost 3.
    #[test]
    fn play_cost_full_without_named_partner() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].hand = vec!["EX2-045".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 0, "3 − 3 paid = 0");
    }

    // box2 [Your Turn]: Calumon can't attack on its controller's turn.
    #[test]
    fn cant_attack_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX2-045"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
    }

    // box3 [Your Turn]: when your Guilmon digivolves into Growlmon, suspend Calumon → +1 memory,
    // draw 1, and +3000 DP to a chosen Digimon for the turn.
    #[test]
    fn on_digivolve_suspend_for_memory_draw_and_buff() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON]);
        let mut g = game();
        // Enough memory that paying the digivolve cost (2) and Calumon's +1 leaves memory on p0's
        // side — otherwise the turn ends immediately and the "for the turn" buff ages out.
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX2-045"])); // Calumon
        g.players[0].battle.push(inst(2, &["T-GUIL"])); // the digivolving Guilmon
        g.players[0].hand = vec!["T-GROWL".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 4]; // §8-1-3 draw + the Draw-1
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend Calumon
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.label.as_ref(),
                        Some(BUFF_PICK.text())
                    );
                    assert!(e.game().players[0].battle[0].suspended);
                    assert_eq!(
                        e.game().players[0].hand.len(),
                        hand_before + 1,
                        "Draw completed before DP selection"
                    );
                    assert_eq!(e.game().memory, 4, "memory gained before DP selection");
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 2),
                        5000,
                        "DP not yet applied"
                    );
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
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Calumon suspended as the cost"
        );
        // Digivolving Guilmon→Growlmon paid 2 memory (5 → 3); Calumon then gained 1 → 4.
        assert_eq!(
            c.memory, 4,
            "Calumon's +1 memory over the -2 digivolve cost"
        );
        // hand: −1 (Growlmon played to digivolve) then §8-1-3 draw +1 then the box3 Draw 1 +1 = net +1.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "digivolve draw + Draw 1"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            5000 + 3000,
            "the digivolved Digimon got +3000 DP for the turn"
        );
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }

    #[test]
    fn empty_draw_does_not_stop_memory_or_dp_benefits() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON]);
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX2-045"]));
        g.players[0].battle.push(inst(2, &["T-GUIL"]));
        g.players[0].hand = vec!["T-GROWL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_buff_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.label.as_ref(),
                        Some(BUFF_PICK.text())
                    );
                    saw_buff_pick = true;
                    assert!(e.game().players[0].battle[0].suspended);
                    assert!(e.game().players[0].hand.is_empty());
                    assert_eq!(
                        e.game().memory,
                        4,
                        "empty Draw still followed by memory before DP selection"
                    );
                    assert_eq!(crate::effective_dp(e.game(), &reg, 2), 5000);
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "decision loop finished");
        assert!(saw_buff_pick);
        assert_eq!(e.committed().memory, 4);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 2), 8000);
    }

    // §15-7-2: an unpayable suspend cost must not offer the optional effect.
    //
    // Before the fix the gate asked only `is_suspended`, so the engine DID offer the choice; a
    // "yes" then had `Sim::suspend` refuse the rotation per §15-1-3 while the Draw / GainMemory /
    // ModifyDp beside it all landed — the whole benefit for no cost. This test answers "yes" to
    // every yes/no precisely so that a reverted fix takes the free ride and goes red on all four
    // asserts below.
    #[test]
    fn a_calumon_that_cannot_suspend_is_never_offered_the_cost() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &GROWLMON, &SUSPEND_LOCK]);
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX2-045"])); // Calumon
        g.players[0].battle.push(inst(2, &["T-GUIL"])); // the digivolving Guilmon
        g.players[1].battle.push(inst(9, &["T-LOCK"])); // locks every player-0 Digimon
        g.players[0].hand = vec!["T-GROWL".into()];
        g.players[0].deck = vec!["T-GUIL".into(); 4];
        let hand_before = g.players[0].hand.len();
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the fixture really does lock Calumon out of suspending"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut offered_a_yes_no = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                offered_a_yes_no = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered_a_yes_no = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !offered_a_yes_no,
            "an unpayable §15-7 cost must never reach the player as a choice"
        );
        let c = e.committed();
        assert_eq!(c.memory, 3, "only the -2 digivolve cost: no +1 memory");
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "only the §8-1-3 digivolve draw: no ＜Draw 1＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            5000,
            "no +3000 DP without a paid cost"
        );
    }
}
