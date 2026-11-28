//! BT19-044 Terriermon（テリアモン） — Green Digimon / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Beast].
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Start of Your Main Phase] If you have [Henry Wong] or [Calumon], gain 1 memory.
//! Inherited: [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.
//! Security: (none)
//!
//! - effect[0] `[Start of Your Main Phase]` (`When::StartOf(Phase::Main)`): gain 1 memory if the
//!   controller has a [Henry Wong] OR [Calumon]-named card in play (battle area, Tamer or Digimon —
//!   `controls_field_card` + `name_is`). No pick / no gate. The BT19-007 Guilmon idiom.
//! - inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`):
//!   suspend 1 of the opponent's field Digimon (mandatory — no "you may"); skipped when the
//!   opponent has none.

use crate::card_query::catalog::bt19_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_044::SUSPEND_PROMPT;

/// "[Henry Wong] or [Calumon]" — bracket-name references (§2-3-1 exact, alias-aware via `name_is`).
fn henry_or_calumon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1) || d.matches_name(&query::NAME_EXACT_2)
}

/// `[Start of Your Main Phase]`: gain 1 memory if you control a [Henry Wong]/[Calumon] card.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        henry_or_calumon(d)
    }) {
        return Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]));
    }
    Ok(Outcome::Nothing)
}

/// Inherited `[When Attacking][Once Per Turn]`: suspend 1 of the opponent's Digimon.
fn inherited_suspend_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon to suspend
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-044",
    name: "テリアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have [Henry Wong] or [Calumon], gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の「李健良」/「クルモン」がいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方「李健良」/「古樂獸」，記憶體+1。",
                "【我方的主要阶段开始时】若我方的场上存在“李健良”/“古乐兽”，则内存值+1。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_suspend_opponent(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HENRY: CardDef = CardDef {
        number: "T-HEN",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTH",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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

    #[test]
    fn digivolve_line_is_single_colour() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [Start of Your Main Phase] with a [Henry Wong] in play → gain 1 memory.
    #[test]
    fn start_main_with_henry_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HENRY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-044"]));
        g.players[0].battle.push(inst(2, &["T-HEN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "gained 1 memory (controls [Henry Wong])"
        );
    }

    // [Start of Your Main Phase] with no [Henry Wong]/[Calumon] → no memory gain.
    #[test]
    fn start_main_without_named_no_gain() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-044"]));
        g.players[0].battle.push(inst(2, &["T-OTH"])); // not Henry/Calumon
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            2,
            "no qualifying card → no memory gain"
        );
    }

    // Inherited [When Attacking]: a buried Terriermon's carrier attacks → suspend 1 opp Digimon.
    #[test]
    fn inherited_suspends_on_attack() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Terriermon buried under the attacking carrier → its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT19-044", "T-CAR"]));
        g.players[1].battle.push(inst(2, &["T-OPP"])); // an unsuspended opp Digimon
        g.players[1].security = vec!["T-OPP".into()]; // a security card so attacking the player is legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the inherited [When Attacking] suspended the opponent's Digimon"
        );
    }
}
