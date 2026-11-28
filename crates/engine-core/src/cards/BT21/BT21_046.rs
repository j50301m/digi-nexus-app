//! BT21-046 Dracomon (X Antibody)（ドラコモンX抗体） — Digimon / Green·Blue / Lv.3 / DP 3000 / play 4 / Rookie / Data /
//!   [Dragon]·[X Antibody].
//! Digivolve: Green·Blue Lv.2: Cost 1.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Dracomon]: Cost 0
//!   [Start of Your Main Phase] [When Digivolving] This Digimon may digivolve into [Coredramon] in the
//!     hand without paying the cost.
//! [Inherited] [End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a
//!   Digimon card in the hand.
//! [Security] (none)
//! (no official Q&A)

use crate::card_query::catalog::bt21_046 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_046::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt21_046::DIGIVOLVE_PICK;

/// "[Coredramon] in its name" — a Digimon card whose name contains Coredramon.
fn coredramon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_COREDRAMON.matches(&d)
}

/// The hand slots this Digimon may digivolve into — the engine's own enumeration on the axes the
/// op below declares, narrowed by the face's own 「コアドラモン」.
fn eligible_slots(ctx: &Ctx, me: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt21_046::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &coredramon,
    )
}

fn free_digivolve_into_coredramon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let hand_cands: Vec<usize> = eligible_slots(ctx, me.clone());
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        // "without paying the cost" waives the price only — the printed line still has to hold (Q1740).
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt21_046::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-046",
    name: "ドラコモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed Green·Blue Lv.2 cost-1 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dracomon]: Cost 0 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("ドラコモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon card in the hand.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [When Digivolving] This Digimon may digivolve into [Coredramon] in the hand without paying the cost.",
                "【自分のメインフェイズ開始時】【進化時】このデジモンを手札の「コアドラモン」にコストを支払わずに進化できる。",
                "【我方主要階段開始時】【進化時】此數碼寶貝不需耗費消耗值即可進化成手牌中的「核龍獸」。",
                "【我方的主要阶段开始时】【进化时】可以不支付费用将此数码宝贝进化成手牌中的“核龙兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_digivolve_into_coredramon(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_digivolve_into_coredramon(ctx),
            },
        ),
        // inherited [End of Your Turn] granted DNA digivolution (shared body).
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_granted_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC2: CardDef = CardDef {
        number: "T-S2",
        name: "ドラコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static CORE: CardDef = CardDef {
        number: "T-CORE",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    /// A [Coredramon] whose only line wants a YELLOW Lv.3 — this green/blue Lv.3 never meets it.
    static CORE_YELLOW_LINE: CardDef = CardDef {
        number: "T-CORY",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Runs to idle, recording whether a yes/no gate was asked and every card list it offered.
    fn run_to_idle(e: &mut Engine<'_>, mut r: StepResult) -> (bool, Vec<Vec<CardId>>) {
        let mut gate = false;
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(e) {
                gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        (gate, offered)
    }

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        // Printed "Green·Blue" digivolve = OR (§4-24): every printed COLOUR line is single-colour.
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        // X-Antibody trait canonical is the HYPHEN form; the name keeps the SPACE form.
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert!(crate::test_name_is(&CARD, "ドラコモンX抗体"));
    }

    // [Start of Your Main Phase]: digivolve into a hand [Coredramon] for free (separate effect slot
    // from [When Digivolving]'s identical body).
    #[test]
    fn start_of_main_free_into_coredramon() {
        let reg = Registry::new(vec![&CARD, &CORE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-046"]));
        g.players[0].hand = vec!["T-CORE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-CORE"),
            "digivolved into the hand [Coredramon] for free at start of main"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — a yellow
    // Lv.3 line refuses this green/blue Lv.3 source, so there is nothing to ask about.
    #[test]
    fn a_source_the_printed_line_rejects_is_never_asked_about() {
        let reg = Registry::new(vec![&CARD, &CORE_YELLOW_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-046"]));
        g.players[0].hand = vec!["T-CORY".into()];
        g.players[0].deck = vec!["T-CORY".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        let (gate, _) = run_to_idle(&mut e, r);
        assert!(!gate, "no line accepts the source → no gate");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(me.stack(), ["BT21-046"], "the stack is untouched");
        assert_eq!(c.players[0].hand, ["T-CORY"], "the card stayed in hand");
        assert_eq!(c.memory, 3);
    }

    // Beside a usable [Coredramon] the gate IS asked, and only the card a printed line accepts is
    // offered.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &CORE, &CORE_YELLOW_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-046"]));
        g.players[0].hand = vec!["T-CORY".into(), "T-CORE".into()];
        g.players[0].deck = vec!["T-CORY".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        let (gate, offered) = run_to_idle(&mut e, r);
        assert!(gate, "a usable target exists → the gate is asked");
        assert_eq!(
            offered,
            vec![vec!["T-CORE".to_string()]],
            "the yellow-line [Coredramon] is not a candidate"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(me.stack_top().map(String::as_str), Some("T-CORE"));
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-CORY"),
            "the yellow-line copy stayed in hand"
        );
    }

    // inherited [End of Your Turn]: a buried Dracomon (X Antibody) offers the granted DNA digivolve
    // (shared `common::end_of_turn_granted_dna` body).
    #[test]
    fn inherited_end_of_turn_offers_dna() {
        static BLUE4: CardDef = CardDef {
            number: "T-B4X",
            name: "Blue4monX",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static GREEN4: CardDef = CardDef {
            number: "T-G4X",
            name: "Green4monX",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static DNAMON: CardDef = CardDef {
            number: "T-DNAX",
            name: "DnamonX",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Green),
                    level: Some(4),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE4, &GREEN4, &DNAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0), so we can observe the result
        g.next_iid = 100;
        // Dracomon (X Antibody) buried under a blue Lv.4 host; a green Lv.4 is the other source.
        g.players[0].battle.push(inst(1, &["BT21-046", "T-B4X"]));
        g.players[0].battle.push(inst(2, &["T-G4X"]));
        g.players[0].hand = vec!["T-DNAX".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNAX"))
            .expect("DNA-digivolved Dnamon on the field");
        assert!(dna.stack().iter().any(|c| c == "BT21-046"));
        assert!(dna.stack().iter().any(|c| c == "T-G4X"));
    }

    // [When Digivolving]: digivolve into a hand [Coredramon] for free (cost 0).
    #[test]
    fn when_digivolving_free_into_coredramon() {
        let reg = Registry::new(vec![&CARD, &SRC2, &CORE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        // A Lv.2 green source on field; digivolve BT21-046 onto it (green Lv.2 line cost 1).
        g.players[0].battle.push(inst(1, &["T-S2"]));
        g.players[0].hand = vec!["BT21-046".into(), "T-CORE".into()];
        g.players[0].deck = vec!["T-CORE".into(); 3]; // §8-1-3 draw fodder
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
                // The Dracomon source matches BOTH the green-Lv.2 (cost 1) and the [Dracomon]
                // name_exact (cost 0) lines → ChooseMode over distinct costs [0, 1].
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-CORE"),
            "digivolved into the hand [Coredramon] for free"
        );
    }
}
