//! BT23-008 Greymon（グレイモン） — Digimon / Red / Lv.4 / DP 5000 / play 6 / Champion / Vaccine /
//!   [Dinosaur]/[CS].
//! Digivolve: Red Lv.3: Cost 2 / Blue Lv.3: Cost 2 (§4-24 two single-colour OR lines — the dump's
//!   dual `colors:["red","blue"]` entry). [Special Digivolution Condition] [Digivolve] Lv.3
//!   w/[Agumon] in name or w/[CS] trait: Cost 2 (an OR → two more lines: name-contains + trait).
//! [Effect]
//!   ＜Raid＞
//!   [Main] [Once Per Turn] By placing this Digimon's top stacked card as its bottom digivolution
//!     card, you may play 1 [Gabumon] or [Nokia Shiramine] from your hand with the play cost
//!     reduced by 2.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q5216, Q5217, Q5218, Q5219.

use crate::card_query::catalog::bt23_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_008::CYCLE_GATE;
use crate::decision::prompt::catalog::bt23_008::PLAY_PICK;

/// Q5217: the §15-7 place cost is payable iff the carrier has ≥2 stacked cards (a top to move +
/// a card beneath to become the new active top). Gates `can_activate_main`.
fn main_cycle_payable(ctx: &Ctx) -> bool {
    ctx.self_iid
        .clone()
        .clone()
        .is_some_and(|iid| common::digivolution_card_count(ctx.game, iid) >= 1)
}

/// A `[Gabumon]` / `[Nokia Shiramine]` bare-name hand card (§2-3-1-2 exact, alias-aware).
fn gabumon_or_nokia(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_GABUMON.matches(&d) || query::NAME_EXACT_2.matches(&d)
}

/// `[Main][OPT]`: by cycling this Digimon's top to its bottom digivolution card, you may play 1
/// [Gabumon]/[Nokia Shiramine] from hand with the play cost reduced by 2.
static MAIN_CYCLE_THEN_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&CYCLE_GATE),
        payment: CostPlan::One(CostPart::CycleTopToBottom {
            host: CostPlacementHost::This,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            {
                let mut ops: Vec<Op> = Vec::new();
                // §15-7-5: the cost may be paid regardless of whether the play can happen; the play itself
                // is a "you may" — gated separately when a candidate exists.
                let p = ctx.controller;
                let cand: Vec<usize> = ctx
                    .game
                    .own_hand()
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| ctx.registry.get(c).is_some_and(gabumon_or_nokia))
                    .map(|(i, _)| i)
                    .collect();
                if !cand.is_empty() {
                    let opts: Vec<CardId> = cand
                        .iter()
                        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                        .collect();
                    if let Some(&pos) = ctx
                        .for_play(
                            p,
                            CardZone::Hand,
                            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                        )?
                        .first()
                        && let Some(&index) = cand.get(pos)
                    {
                        ops.push(Op::PlayCardFromZone {
                            player: p,
                            zone: Zone::Hand,
                            index,
                            payment: Payment::PrintedCost { discount: 2 }, // "with the play cost reduced by 2" — pays the remainder
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        });
                    }
                }
                Ok(ops_or_nothing(ops))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-008",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24 DUAL printed line: two single-colour OR lines (NOT &[Red, Blue]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Agumon] in name OR w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::CS],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】[ターンに1回]",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] By placing this Digimon's top stacked card as its bottom digivolution card, you may play 1 [Gabumon] or [Nokia Shiramine] from your hand with the play cost reduced by 2.",
            "【メイン】[ターンに1回]このデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、自分の手札から、「ガブモン」/「白峰ノキア」1枚を支払う登場コスト-2で登場できる。",
            "【主要】［每回合1次］將1張疊放在此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，從我方手牌中，1張「加布獸」/「白峰諾奇雅」耗費登場消耗值-2即可登場。",
            "【主要】[每回合1次]可将重叠在此数码宝贝最上方的1张卡牌置于此数码宝贝的进化源最下方，并可以从我方的手牌中，以需支付的登场费用-2登场1张“加布兽”/“白峰乃树爱”。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(main_cycle_payable)),
            stages: &MAIN_CYCLE_THEN_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GABU: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    #[test]
    fn digivolve_lines_are_single_colour_or_split() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "red + blue + [Agumon]-name + [CS]-trait lines"
        );
        assert!(
            CARD.digivolve.iter().any(|r| r.name == Some("アグモン")),
            "the name line is name-CONTAINS ([Agumon] in name)"
        );
        assert!(CARD.properties.contains(&Property::Raid));
    }

    // [Main] (Q5216): cycle Greymon under its own stack, then play a [Gabumon] paying 3 − 2 = 1.
    #[test]
    fn main_cycles_top_then_plays_discounted() {
        let reg = Registry::new(vec![&CARD, &BASE, &GABU]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE", "BT23-008"])); // Greymon on top
        g.players[0].hand = vec!["T-GABU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // the cycle gate, then the play gate
            };
        }
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.first().map(String::as_str),
            Some("BT23-008"),
            "Greymon moved to the bottom (Q5216)"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("T-BASE"),
            "the card beneath is the new top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GABU")),
            "the [Gabumon] was played"
        );
        assert_eq!(c.memory, 4, "play cost 3 − 2 = 1 paid (5 → 4)");
    }

    // Q5217: with NO digivolution cards the [Main] is not offered.
    #[test]
    fn q5217_not_activatable_without_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &GABU]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT23-008"])); // a lone top — no card beneath
        g.players[0].hand = vec!["T-GABU".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "Q5217: the [Main] can't be activated without digivolution cards"
        );
    }

    // §15-7-5: the cost may be paid with NO playable hand card — the cycle still happens.
    #[test]
    fn cycle_alone_is_legal_without_hand_candidates() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE", "BT23-008"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.first().map(String::as_str),
            Some("BT23-008"),
            "the cycle still ran"
        );
        assert_eq!(c.memory, 5, "no play happened — no cost paid");
    }

    // Inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_dp_boost_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT23-008", "T-BASE"])); // Greymon buried
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no boost on the opponent's turn"
        );
    }
}
