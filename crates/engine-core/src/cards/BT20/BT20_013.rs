//! BT20-013 BaoHuckmon（バオハックモン） — Digimon / Red / Lv.4 / DP 5000 / play 5 / Champion / Data / [Dinosaur].
//! Digivolve: Red Lv.3: Cost 2.
//! [Effect]
//!   [Main] [Once Per Turn] You may play 1 Digimon card with [Sistermon] or [Gankoomon] in its name
//!     from your hand with the play cost reduced by 2.
//! [Inherited]
//!   [Your Turn] All of your Digimon get +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q4293, Q4294.

use crate::card_query::catalog::bt20_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_013::PLAY_GATE;
use crate::decision::prompt::catalog::bt20_013::PLAY_PICK;

/// A Digimon card with [Sistermon] OR [Gankoomon] in its name (alias-aware).
fn sistermon_or_gankoomon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_1.matches(&d) || query::NAME_CONTAINS_GANKOOMON.matches(&d))
}

/// `[Main][OPT]`: optionally play 1 [Sistermon]/[Gankoomon]-name Digimon from hand at −2 cost.
fn main_play_discounted(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(sistermon_or_gankoomon))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&sel) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(sel) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::PrintedCost { discount: 2 },
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT20-013",
    name: "バオハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】[ターンに1回]",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] You may play 1 Digimon card with [Sistermon] or [Gankoomon] in its name from your hand with the play cost reduced by 2.",
            "【メイン】[ターンに1回]自分の手札から、名称に「シスタモン」/「ガンクゥモン」を含むデジモンカード1枚を支払う登場コスト-2で登場できる。",
            "【主要】［每回合1次］從我方手牌中，1張名稱包含「修女獸」/「頑固獸」的數碼寶貝卡耗費登場消耗值-2即可登場。",
            "【主要】[每回合1次]可以从我方的手牌中，以需支付的登场费用-2登场1张名称中包含“修女兽”/“顽固兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| main_play_discounted(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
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

    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // [Main][OPT]: play a [Sistermon]-name Digimon (cost 5) from hand at −2 → pays 3 memory.
    #[test]
    fn main_plays_sistermon_discounted_by_2() {
        let reg = Registry::new(vec![&CARD, &SISTERMON]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-013"]));
        g.players[0].hand = vec!["T-SIS".into()];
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
            "the [Sistermon] Digimon entered the field"
        );
        // memory 10 − (5 − 2) = 7.
        assert_eq!(
            crate::memory_from(c, 0),
            7,
            "play cost reduced by 2 (paid 3)"
        );
    }

    // The [Main] gate is offered ONLY when a [Sistermon]/[Gankoomon]-name Digimon is in hand.
    #[test]
    fn main_no_gate_without_candidate() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-013"]));
        g.players[0].hand = vec!["T-OTH".into()]; // not a [Sistermon]/[Gankoomon]
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no candidate → no gate, effect is a no-op"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OTH")),
            "the non-[Sistermon]/[Gankoomon] card was not played"
        );
    }

    // Inherited [Your Turn]: a buried BaoHuckmon gives every friendly field Digimon +1000 DP.
    #[test]
    fn inherited_grants_all_your_digimon_dp_1000() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = base();
        // BaoHuckmon buried under a Lv.4 (its own stack) + a separate friendly Digimon.
        g.players[0].battle.push(inst(1, &["BT20-013", "T-SIS"]));
        g.players[0].battle.push(inst(2, &["T-SRC3"]));
        let reg2 = Registry::new(vec![&CARD, &SISTERMON, &SRC3]);
        // iid 1: SISTERMON 5000 + 1000 = 6000; iid 2: SRC3 3000 + 1000 = 4000.
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg2, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg2, 1),
            6000,
            "carrier itself +1000"
        );
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg2, 2, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg2, 2),
            4000,
            "another friendly +1000"
        );
        let _ = reg;
        // OPPONENT's turn → no bonus.
        let mut g2 = base();
        g2.turn = 1;
        g2.players[0].battle.push(inst(2, &["T-SRC3"]));
        g2.players[0].battle.push(inst(1, &["BT20-013", "T-SIS"]));
        g2.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg2, 2, 3000);
        assert_eq!(
            crate::effective_dp(&g2, &reg2, 2),
            3000,
            "opponent's turn → no +1000"
        );
    }
}
