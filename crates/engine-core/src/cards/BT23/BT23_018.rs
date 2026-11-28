//! BT23-018 Garurumon（ガルルモン） — Digimon / Blue / Lv.4 / DP 5000 / play 6 / Champion / Vaccine /
//!   [Beast][CS].
//! Digivolve: Blue·Red Lv.3: Cost 2 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Gabumon] in name or w/[CS] trait: Cost 2.
//! [Effect]
//!   ＜Jamming＞
//!   [Main] [Once Per Turn] By placing this Digimon's top stacked card as its bottom digivolution
//!     card, you may play 1 [Agumon] or [Nokia Shiramine] from your hand with the play cost reduced
//!     by 2.
//! [Inherited]
//!   [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5236, Q5237, Q5238, Q5239.

use crate::card_query::catalog::bt23_018 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_018::CYCLE_GATE;
use crate::decision::prompt::catalog::bt23_018::PLAY_PICK;

/// A name-exact [Agumon] or [Nokia Shiramine] card (§2-3-1-2 bare-bracket names, alias-aware).
fn agumon_or_nokia(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_AGUMON.matches(&d) || query::NAME_EXACT_2.matches(&d)
}

/// Printed `[Main][OPT]`: pay the top→bottom place cost, then optionally play 1 [Agumon] /
/// [Nokia Shiramine] from hand with the play cost reduced by 2.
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
                // "you may play 1 [Agumon] or [Nokia Shiramine] from your hand with the play cost reduced by 2."
                let p = ctx.controller;
                let cands: Vec<usize> = ctx
                    .game
                    .own_hand()
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| ctx.registry.get(c).is_some_and(agumon_or_nokia))
                    .map(|(i, _)| i)
                    .collect();
                if !cands.is_empty() {
                    let opts: Vec<CardId> = cands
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
                        && let Some(&index) = cands.get(pos)
                    {
                        ops.push(Op::PlayCardFromZone {
                            player: p,
                            zone: Zone::Hand,
                            index,
                            payment: Payment::PrintedCost { discount: 2 }, // discounted, NOT free — the remainder is still paid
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
    number: "BT23-018",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Gabumon] in name or w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("ガブモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::CS],
    properties: &[Property::Jamming],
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
            "[Main] [Once Per Turn] By placing this Digimon's top stacked card as its bottom digivolution card, you may play 1 [Agumon] or [Nokia Shiramine] from your hand with the play cost reduced by 2.",
            "【メイン】[ターンに1回]このデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、自分の手札から、「アグモン」/「白峰ノキア」1枚を支払う登場コスト-2で登場できる。",
            "【主要】［每回合1次］將1張疊放在此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，從我方手牌中，1張「亞古獸」/「白峰諾奇雅」耗費登場消耗值-2即可登場。",
            "【主要】[每回合1次]可将重叠在此数码宝贝最上方的1张卡牌置于此数码宝贝的进化源最下方，并可以从我方的手牌中，以需支付的登场费用-2登场1张“亚古兽”/“白峰乃树爱”。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(cs_cycle_payable)),
            stages: &MAIN_CYCLE_THEN_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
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

    static GAB3: CardDef = CardDef {
        number: "T-GAB3",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static AGU: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ガブモン") && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(CARD.properties.contains(&Property::Jamming));
    }

    // [Main]: pay the top→bottom place cost, then play Agumon from hand for 3-2 = 1 memory.
    #[test]
    fn main_cycles_top_and_plays_agumon_discounted() {
        let reg = Registry::new(vec![&CARD, &GAB3, &AGU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Stack (bottom→top): [Gabumon, Garurumon] — the top (Garurumon) is placed at the bottom.
        g.players[0].battle.push(inst(1, &["T-GAB3", "BT23-018"]));
        g.players[0].hand = vec!["T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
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
            Some("BT23-018"),
            "Garurumon moved to the bottom"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("T-GAB3"),
            "Gabumon is the new top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AGU")),
            "Agumon was played"
        );
        assert_eq!(c.memory, 5, "Agumon paid 3-2 = 1 memory (6 -> 5)");
    }

    // Q5237: with no digivolution cards the [Main] is not offered.
    #[test]
    fn q5237_main_not_offered_without_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &AGU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-018"])); // single-card stack
        g.players[0].hand = vec!["T-AGU".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the place-cost is unpayable without digivolution cards (Q5237)"
        );
    }

    // Inherited [Opponent's Turn] +2000 DP: live only on the opponent's turn.
    #[test]
    fn inherited_dp_plus_2000_on_opponents_turn_only() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-018", "T-CARR"]));
        g.turn = 1; // opponent's turn (relative to p0, the carrier's controller)
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "+2000 on the opponent's turn"
        );
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "printed DP on your own turn"
        );
    }
}
