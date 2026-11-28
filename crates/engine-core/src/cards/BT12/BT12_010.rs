//! BT12-010 Growlmon（グラウモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dark Dragon], Virus.
//! Digivolve: Red Lv.3: Cost 2.
//! [Effect] [When Digivolving] If you don't have [Takato Matsuki] in play, you may play 1 [Takato
//!          Matsuki] from your hand without paying the cost.
//! [Inherited] [Your Turn] While this Digimon has [Growlmon] or [Gallantmon] in its name, it gets
//!             +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt12_010 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_010::PLAY_GATE;

fn is_takato(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you don't have [Takato Matsuki] in play" — no controller field instance is named Takato.
    let has_takato_in_play = ctx
        .game
        .battle(ctx.controller)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_takato(&d)));
    if has_takato_in_play {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |card| (is_takato)(&card), &PLAY_GATE)
}

/// inherited `[Your Turn]` +2000 DP while the carrier's name contains [Growlmon] or [Gallantmon].
fn dp_while_growlmon_or_gallantmon_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-010",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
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
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[EffectText {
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
            "[When Digivolving] If you don't have [Takato Matsuki] in play, you may play 1 [Takato Matsuki] from your hand without paying the cost.",
            "【進化時】自分の「松田啓人」がいないとき、自分の手札から、「松田啓人」1枚をコストを支払わずに登場できる。",
            "【進化時】場上不存在我方的「松田啟人」時，從我方手牌中，1張「松田啟人」不需耗費消耗值即可登場。",
            "【进化时】当我方的场上不存在“松田启人”时，可以从我方的手牌中，不支付费用登场1张“松田启人”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: dp_while_growlmon_or_gallantmon_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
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
    static TAKATO: CardDef = CardDef {
        number: "T-TAK",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with no Takato in play → play Takato from hand free.
    #[test]
    fn when_digivolving_plays_takato_free() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &TAKATO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GUIL"]));
        g.players[0].hand = vec!["BT12-010".into(), "T-TAK".into()];
        g.players[0].deck = vec!["T-GUIL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAK")),
            "Takato was played for free"
        );
    }

    // Takato already in play → the [When Digivolving] is skipped (no gate).
    #[test]
    fn when_digivolving_skips_if_takato_in_play() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &TAKATO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GUIL"]));
        g.players[0].battle.push(inst(2, &["T-TAK"])); // a Takato already in play
        g.players[0].hand = vec!["BT12-010".into(), "T-TAK".into()];
        g.players[0].deck = vec!["T-GUIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(gates, 0, "Takato already in play → no gate");
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-TAK"),
            "the hand Takato stayed in hand"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        static HOST: CardDef = CardDef {
            number: "TEST-DP-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            name: "デュークモン",
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
        host.suspended = false;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}
