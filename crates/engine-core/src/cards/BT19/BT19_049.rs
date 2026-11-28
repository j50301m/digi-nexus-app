//! BT19-049 Gargomon（ガルゴモン） — Green Digimon / Lv.4 / DP 5000 / play 5 / digivolve Green 2 from Lv.3 /
//!   Champion / Vaccine / [Beastkin].
//! Effect: [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Henry Wong] from your
//!           hand without paying the cost.
//! Inherited: [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.
//! Security: (none)
//! Q&A: Q3104 — the [When Digivolving] effect may play EX4-063 [Henry Wong & Shu-Chong Wong] (a card
//!   with [Henry Wong] in its name), i.e. the play target is name-CONTAINS [Henry Wong].
//!
//! - effect[0] `[When Digivolving]`: gate on "1 or fewer Tamers" (the controller's battle-area
//!   Tamers), then the optional "you may play 1 [Henry Wong] from hand for free" — a labeled yes/no
//!   gate then a mandatory pick (`common::play_one_card_from_zones_gated`, plays by the card's own
//!   type → Henry Wong enters as a Tamer). Q3104: the target is name-CONTAINS [Henry Wong].
//! - inherited `[When Attacking][Once Per Turn]`: suspend 1 of the opponent's Digimon (mandatory when
//!   a target exists).

use crate::card_query::catalog::bt19_049 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_049::PLAY_HENRY_GATE;
use crate::decision::prompt::catalog::bt19_049::SUSPEND_PROMPT;

/// "[Henry Wong]" — name-CONTAINS, alias-aware (Q3104 includes EX4-063 [Henry Wong & Shu-Chong Wong]).
fn is_henry_wong(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// The controller's battle-area Tamer count ("1 or fewer Tamers").
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_henry_wong, &PLAY_HENRY_GATE)
}

/// inherited `[When Attacking][Once Per Turn]`: suspend 1 opponent Digimon (mandatory when one exists).
fn inherited_attack_suspend(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT19-049",
    name: "ガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体をレストさせる。",
                "【攻擊時】［每回合1次］使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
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
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Henry Wong] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「李健良」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「李健良」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“李健良”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HENRY: CardDef = CardDef {
        number: "BT19-085",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with 0 Tamers → may play [Henry Wong] from hand for free.
    #[test]
    fn digivolving_plays_henry_when_few_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &HENRY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // green Lv.3 source
        g.players[0].hand = vec!["BT19-049".into(), "BT19-085".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 draw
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-085")),
            "Henry Wong was played from hand as a Tamer"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT19-085"),
            "left the hand"
        );
    }

    // The ≤1-Tamer gate: with 2 Tamers already in play, the [When Digivolving] does nothing.
    #[test]
    fn digivolving_skips_when_two_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &HENRY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(2, &["BT19-085"])); // Tamer #1
        g.players[0].battle.push(inst(3, &["BT19-085"])); // Tamer #2 → 2 Tamers (> 1)
        g.players[0].hand = vec!["BT19-049".into(), "BT19-085".into()];
        g.players[0].deck = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!any_gate, "no play offered with 2 Tamers in play");
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|x| x == "BT19-085"),
            "Henry stayed in hand"
        );
    }

    // Inherited [When Attacking][OPT]: a buried Gargomon suspends an opponent Digimon when its carrier
    // attacks.
    #[test]
    fn inherited_attack_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // A Lv.6-ish carrier over Gargomon, attacking the player.
        g.players[0].battle.push(inst(1, &["BT19-049", "T-SRC3"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the inherited [When Attacking] suspended the opponent Digimon"
        );
    }
}
