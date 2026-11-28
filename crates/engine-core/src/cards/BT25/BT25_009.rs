//! BT25-009 Bearmon（ベアモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Beast]/[Iliad]/[TS].
//! Digivolve: Red Lv.2: Cost 0 / Green Lv.2: Cost 0 (§4-24 dual dump row `colors:["red","green"]`
//!   = TWO single-colour OR lines, never an AND).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a
//!     Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its
//!     traits or the [TS] trait in the hand without paying the cost.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: Q6253 — "4 or less memory" = the memory gauge at 4 or FURTHER TO THE RIGHT on your side
//!   (i.e. ≤4 from your point of view — 4, 3, …, 0 and anywhere on the opponent's side all
//!   qualify).
//!
//! Q&A references: Q3377.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_009::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_009::DIGIVOLVE_PICK;

/// The digivolve-target pool: 「特徴に「獣」を含むか特徴「TS」を持つデジモンカード」.
fn beast_family_or_ts(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt25_009::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_009::TRAIT_CONTAINS_1.matches(&d))
}

/// `[Start of Your Main Phase]`: with 4 or less memory (Q6253 — your point of view, negative
/// included), this Digimon may digivolve into a matching hand Digimon card for free
/// (requirements respected, cost waived).
fn start_of_main_free_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "without paying the cost" waives only the cost.
    let cands: Vec<usize> =
        ctx.blast_digivolve_candidates(&me, CardZone::Hand, &beast_family_or_ts);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&sel) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(sel).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::WithoutPaying, // "without paying the cost" — free, requirements still enforced
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-009",
    name: "ベアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 dual printed line: two single-colour OR lines (never &[Red, Green]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] If you have 4 or less memory, this Digimon may digivolve into a Digimon card with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [TS] trait in the hand without paying the cost.",
            "【自分のメインフェイズ開始時】メモリーが4以下なら、このデジモンを手札の特徴に「獣」を含むか特徴「TS」を持つデジモンカードにコストを支払わず進化できる。",
            "【我方主要階段開始時】若記憶體在4以下，此數碼寶貝不需耗費消耗值即可進化成手牌中含有「獸」特徵或擁有「TS」特徵的數碼寶貝卡。",
            "【我方的主要阶段开始时】若内存值不多于4，则可以不支付费用将此数码宝贝进化成手牌中的特征中包含“兽”或拥有“TS”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| start_of_main_free_digivolve(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Beast] Lv.4 whose line accepts a red Lv.3 for cost 2 (waived by the free digivolve).
    static BEAST4: CardDef = CardDef {
        number: "T-BST4",
        name: "Beastfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A [Sea Animal]-only Lv.4 with the same line — excluded from the pool (exact equality).
    static SEA4: CardDef = CardDef {
        number: "T-SEA4",
        name: "Seafourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    // A Tamer that gains its controller +3 memory at [Start of Your Turn] — pushes the marker
    // past 4 before the Main phase starts (the pass handover itself always lands memory at 3).
    static MEMTAMER: CardDef = CardDef {
        number: "T-MEM",
        name: "Memtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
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

    /// Player 1 passes; the handover runs p0's Unsuspend→Draw→Breeding→Main, emitting the
    /// `[Start of Your Main Phase]` trigger (memory lands at 3 for p0 unless boosted).
    fn pass_to_p0_main(e: &mut Engine, answer_yes: bool) {
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if !answer_yes && matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(answer_yes)),
            };
        }
        assert_eq!(r, StepResult::Idle);
    }

    fn base_on_opp_turn() -> Game {
        let mut g = Game::new();
        g.turn = 1; // player 1 is about to pass to player 0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -2; // on p1's side (their turn)
        g.next_iid = 30;
        g
    }

    // Pool predicate: [Beast] in, [Sea Animal]-only out (exact equality — the Q5220/Q5221
    // precedent), non-Digimon out.
    #[test]
    fn pool_predicate() {
        assert!(beast_family_or_ts(LiveCard::loose(&BEAST4)));
        assert!(
            !beast_family_or_ts(LiveCard::loose(&SEA4)),
            "[Sea Animal] never satisfies [Beast]/[Animal]"
        );
        static TSOPT: CardDef = CardDef {
            number: "T-TSOPT",
            name: "Tsoption",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            traits: &[crate::TypeTrait::TS],
            ..CardDef::EMPTY
        };
        assert!(
            !beast_family_or_ts(LiveCard::loose(&TSOPT)),
            "Digimon cards only"
        );
    }

    // At the start of your Main with 3 memory (≤4) the free digivolve fires; the [Sea Animal]
    // hand card is never offered.
    #[test]
    fn low_memory_digivolves_free_at_main_start() {
        let reg = Registry::new(vec![&CARD, &BEAST4, &SEA4, &FILL]);
        let mut g = base_on_opp_turn();
        g.players[0].battle.push(inst(1, &["BT25-009"]));
        g.players[0].hand = vec!["T-SEA4".into(), "T-BST4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4]; // turn draw + §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        pass_to_p0_main(&mut e, true);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-BST4"),
            "digivolved into the [Beast] hand card for free"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-SEA4"),
            "[Sea Animal] card kept"
        );
        assert_eq!(crate::memory_from(c, 0), 3, "no digivolution cost paid");
    }

    // With MORE than 4 memory at the Main start (a [Start of Your Turn] +3 boost → 6) the box
    // does not fire.
    #[test]
    fn high_memory_skips() {
        let reg = Registry::new(vec![&CARD, &BEAST4, &MEMTAMER, &FILL]);
        let mut g = base_on_opp_turn();
        g.players[0].battle.push(inst(1, &["BT25-009"]));
        g.players[0].battle.push(inst(2, &["T-MEM"])); // +3 memory at the turn start → 6 (> 4)
        g.players[0].hand = vec!["T-BST4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        pass_to_p0_main(&mut e, true);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(me.stack().len(), 1, "no digivolve — more than 4 memory");
        assert!(c.players[0].hand.iter().any(|h| h == "T-BST4"));
    }

    // Declining the gate keeps the hand card ("may").
    #[test]
    fn decline_keeps_hand() {
        let reg = Registry::new(vec![&CARD, &BEAST4, &FILL]);
        let mut g = base_on_opp_turn();
        g.players[0].battle.push(inst(1, &["BT25-009"]));
        g.players[0].hand = vec!["T-BST4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        pass_to_p0_main(&mut e, false);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(me.stack().len(), 1, "declined — no digivolve");
        assert!(c.players[0].hand.iter().any(|h| h == "T-BST4"));
    }

    // Static shape: OR-split lines + [TS] special line + inherited [All Turns] +1000 DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 0)
        );

        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT25-009", "T-FILL"])); // Bearmon buried
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000 + 1000,
            "[All Turns] +1000"
        );
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000 + 1000, "both turns");
    }
}
