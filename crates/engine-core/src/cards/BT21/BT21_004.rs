//! BT21-004 Koromon（コロモン） — Digi-Egg / Yellow / Lv.2 / In-Training / [Lesser]/[Hero].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your yellow or red Tamers suspend, ＜Draw 1＞.
//! Security: (none)
//!
//! - Inherited `[Your Turn][Once Per Turn]` BOARD OBSERVER (`When::WhenSuspended`, the §4-13 broadcast
//!   over `Event::Suspended`, which fires for Tamers too — BT13-020/BT10-011 idiom): live while Koromon
//!   sits as a digivolution card under a carrier. Gate `[Your Turn]` + the suspended subject is a TAMER
//!   owned by the controller whose EFFECTIVE colours include Yellow or Red → ＜Draw 1＞ (mandatory).
//!   `[Once Per Turn]` is engine-keyed.

use crate::cards::prelude::*;

fn on_your_tamer_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_tamer
            && (m.facts.colors.contains(&Color::Red) || m.facts.colors.contains(&Color::Yellow))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-004",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::HERO],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your yellow or red Tamers suspend, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]黄/赤の自分のテイマーがレストしたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方黃色/紅色馴獸師休息時，《1抽》。",
            "【我方的回合】[每回合1次]当我方的黄色/红色驯兽师转换为休息状态时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_your_tamer_suspended(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper Digimon whose [Main] suspends a chosen battle instance (drives the trigger).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let pool: Vec<crate::InstanceRef> = ctx
                        .game
                        .battle(ctx.controller)
                        .filter(|i| {
                            top_card_def(ctx.game, ctx.registry, i.iid())
                                .is_some_and(|d| d.is_tamer())
                        })
                        .map(|i| i.iid())
                        .collect();
                    let Some(t) = ctx
                        .pick_from_iids_prompt(pool, 1, 1, &PromptRef::position(0))?
                        .first()
                        .cloned()
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: t,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run(tamer: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER, &BLUE_TAMER, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-004", "T-CAR"])); // carrier with Koromon buried
        g.players[0].battle.push(inst(2, &[tamer])); // the Tamer to suspend
        g.players[0].battle.push(inst(3, &["T-SUS"]));
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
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
        e.committed().players[0]
            .hand
            .len()
            .saturating_sub(hand_before)
    }

    #[test]
    fn draws_on_red_tamer_suspend() {
        assert_eq!(run("T-RT"), 1, "a red Tamer suspending drew 1");
    }

    #[test]
    fn no_draw_on_blue_tamer_suspend() {
        assert_eq!(run("T-BT"), 0, "a blue (non-yellow/red) Tamer → no draw");
    }
}
