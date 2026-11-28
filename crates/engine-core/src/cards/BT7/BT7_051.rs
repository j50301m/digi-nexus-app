//! BT7-051 RhinoKabuterimon（ライノカブテリモン） — Green Digimon, Lv.5, DP 8000, play cost 9, Hybrid, [Hybrid]/[Insectoid],
//! Variable.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: When one of your Digimon with a Tamer card in its digivolution cards digivolves into this
//!         card in your hand, reduce the memory cost of the digivolution by 2.
//!         [When Attacking] If a card with [Hybrid] or [Insectoid] in its traits is in this Digimon's
//!         digivolution cards, this Digimon can digivolve into a Digimon card with [Insectoid] or
//!         [Ten Warriors] in its traits in your hand for a memory cost of 3.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_051::ATTACK_GATE;
use crate::decision::prompt::catalog::bt7_051::ATTACK_PICK;

/// "with a Tamer card in its digivolution cards": any card BELOW `source`'s top whose def is a Tamer.
fn source_has_tamer_under(ctx: &Ctx, source: Iid) -> bool {
    ctx.game.instance(&source).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
    })
}

/// effect[0]: the in-hand flat -2 reducer (N1 pool-3) — see the header.
fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !ctx
        .digivolving_digimon_sources()
        .iter()
        .any(|source| source_has_tamer_under(ctx, source.clone()))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

/// "a card with [Hybrid] or [Insectoid] in its traits is in this Digimon's digivolution cards":
/// any card BELOW `me`'s top whose effective traits include "Hybrid" or "Insectoid".
fn qualifying_digivolution_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt7_051::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt7_051::TRAIT_EXACT_2.matches(&d)
        })
    })
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !qualifying_digivolution_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing); // condition unmet
    }
    // Hand candidates: a Digimon card with [Insectoid] OR [Ten Warriors] in its traits whose
    // printed line accepts this Digimon (Q1595: the requirements are NOT ignored).
    let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt7_051::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            crate::card_query::catalog::bt7_051::TRAIT_EXACT_2.matches(&d)
                || crate::card_query::catalog::bt7_051::TRAIT_EXACT_3.matches(&d)
        },
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ATTACK_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().filter_map(|&i| hand.get(i).cloned()).collect();
        let Some(&picked) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &ATTACK_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(picked) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::Specified(3), // "for a memory cost of 3"
            requirements: crate::effect_evolution::catalog::bt7_051::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-051",
    name: "ライノカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    // No `Variable` (Frontier Hybrid attribute) in the engine → `Unknown` (BT4-011/013, BT7-011).
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(9),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    // A Frontier ＜Hybrid＞ Digimon carries [Hybrid] as a TRAIT (「特徴に『ハイブリッド体』」) on top
    // of `Form::Hybrid`.
    traits: &[crate::TypeTrait::INSECTOID],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If a card with [Hybrid] or [Insectoid] in its traits is in this Digimon's digivolution cards, this Digimon can digivolve into a Digimon card with [Insectoid] or [Ten Warriors] in its traits in your hand for a memory cost of 3.",
                "【アタック時】このデジモンの進化元に、特徴に「ハイブリッド体」か「昆虫型」を持つカードがあるとき、このデジモンは手札の特徴に「昆虫型」か「十闘士」を持つデジモンカード1枚に進化コスト3で進化できる。",
                "【攻擊時】此數碼寶貝的進化元中，有擁有「混合體」或「昆蟲型」特徵的卡片時，此數碼寶貝可以進化消耗值3進化成手牌中1張擁有「昆蟲型」或「十鬥士」特徵的數碼寶貝卡。",
                "【攻击时】当此数码宝贝的进化源中存在拥有“混合体”或“昆虫型”特征的卡牌时，可以支付3费用，将此数码宝贝进化成手牌中1张拥有“昆虫型”或“十斗士”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your Digimon with a Tamer card in its digivolution cards digivolves into this card in your hand, reduce the memory cost of the digivolution by 2.",
                "進化元にテイマーカードを持つ自分のデジモンが手札のこのカードに進化するとき、支払う進化コストを-2する。",
                "進化元中持有馴獸師卡的我方數碼寶貝進化成手牌中這張卡片時，耗費進化消耗值-2。",
                "当我方进化源中持有驯兽师卡牌的数码宝贝将要进化成手牌中的此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        }),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.4 source with a Tamer card already in its digivolution cards (for the reducer).
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The carrier whose stack will hold a [Hybrid]-trait digivolution card (for [When Attacking]).
    static HYBRID_UNDER: CardDef = CardDef {
        number: "T-HYBU",
        name: "Hybridunder",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A hand Lv.6 with [Insectoid] trait AND a green Lv.5 digivolve line (so the line ACCEPTS
    // RhinoKabuterimon, Lv.5 green).
    static INSECTOID6: CardDef = CardDef {
        number: "T-INS6",
        name: "Insectoid6",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::INSECTOID],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A hand Lv.6 with [Insectoid] trait but a line that does NOT accept a green Lv.5 (requires a
    // RED Lv.5) — Q1595: requirements not ignored → must NOT be offered.
    static INSECTOID6_RED: CardDef = CardDef {
        number: "T-INS6R",
        name: "Insectoid6red",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::INSECTOID],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0]: digivolving a source that HAS a Tamer under it into RhinoKabuterimon costs 3 − 2 = 1.
    #[test]
    fn reduces_digivolve_cost_when_source_has_tamer_under() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 9;
        g.next_iid = 20;
        // Source iid 1: [TAMER (under), GREEN4 (top)] — a Tamer card in its digivolution cards.
        g.players[0].battle.push(inst(1, &["T-TMR", "T-G4"]));
        g.players[0].hand = vec!["BT7-051".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            start - crate::memory_from(c, 0),
            3 - 2,
            "printed 3 − 2 (Tamer-under reducer) = 1 paid"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT7-051")
        );
    }

    // effect[0]: NO Tamer under the source → no reduction (pays the full printed 3).
    #[test]
    fn no_reduction_without_tamer_under() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 9;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-G4"])); // no Tamer under
        g.players[0].hand = vec!["BT7-051".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            start - crate::memory_from(e.committed(), 0),
            3,
            "full printed 3, no reduction"
        );
    }

    // effect[1]: with a [Hybrid] digivolution card, RhinoKabuterimon attacks and digivolves into a
    // hand [Insectoid] Lv.6 (whose line accepts it) for memory cost 3.
    #[test]
    fn attacking_digivolves_into_valid_insectoid_for_three() {
        let reg = Registry::new(vec![
            &CARD,
            &HYBRID_UNDER,
            &INSECTOID6,
            &INSECTOID6_RED,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Attacker iid 1: [HYBRID_UNDER (under, [Hybrid] trait), BT7-051 (top)].
        let mut atk = inst(1, &["T-HYBU", "BT7-051"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Hand: the valid Insectoid6 (green-Lv5 line) + the invalid red one (Q1595 must reject).
        g.players[0].hand = vec!["T-INS6".into(), "T-INS6R".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw on the digivolve
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the digivolve
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the green-Lv5-accepting Insectoid6 is offered (the red one is excluded).
                    assert!(
                        options.iter().all(|c| c == "T-INS6"),
                        "Q1595: the red-line Insectoid (reqs unmet) must not be offered, got {options:?}"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-INS6"),
            "digivolved into the valid Insectoid"
        );
        assert_eq!(c.memory, 5 - 3, "paid the fixed memory cost 3");
    }

    // effect[1], Q1595: the requirements are NOT ignored. An [Insectoid] whose only line wants a
    // RED Lv.5 refuses green RhinoKabuterimon — with nothing else in hand, nothing is asked.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER, &INSECTOID6_RED, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut atk = inst(1, &["T-HYBU", "BT7-051"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-INS6R".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!saw_gate, "no accepting hand card → no gate is offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-HYBU".to_string(), "BT7-051".to_string()]),
            "the stack is unchanged"
        );
        assert_eq!(c.players[0].hand, ["T-INS6R"], "the card stayed in hand");
        assert_eq!(c.memory, 5, "nothing was paid");
    }

    // effect[1]: no [Hybrid]/[Insectoid] digivolution card → the effect does nothing (no gate).
    #[test]
    fn attacking_no_qualifying_card_does_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER, &INSECTOID6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Attacker iid 1: [FILLER (under, no qualifying trait), BT7-051 (top)].
        let mut atk = inst(1, &["T-FILL", "BT7-051"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-INS6".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT7-051"),
            "still RhinoKabuterimon (no qualifying card)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-INS6"),
            "hand card untouched"
        );
    }
}
