//! BT12-003 Koromon（コロモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When one of your yellow or red Tamers becomes suspended,
//!             1 of your opponent's Digimon gets -1000 DP for the turn.
//! [Security] (none)
//!
//! Inherited `When::WhenSuspended` broadcast reactor (live while Koromon is a digivolution card under
//! the carrier). Gates `[Your Turn]`, the suspended instance being a TAMER the controller owns whose
//! effective colours include yellow or red, then a labeled pick of 1 opponent Digimon → -1000 DP for
//! the turn. `[Once Per Turn]`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_003::DEBUFF_PICK;

fn on_tamer_suspended(ctx: &Ctx) -> RunResult {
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
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-003",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your yellow or red Tamers becomes suspended, 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【自分のターン】[ターンに1回]黄か赤の自分のテイマーがレストしたとき、このターンの間、相手のデジモン1体をDP-1000。",
            "【我方回合】［每回合1次］我方黃色或紅色馴獸師休息時，在這個回合，對方1隻數碼寶貝的DP值-1000。",
            "【我方的回合】[每回合1次]当我方的黄色或红色驯兽师转换为休息状态时，本回合中，对方1只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_tamer_suspended(ctx),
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YR_TAMER: CardDef = CardDef {
        number: "T-YRT",
        name: "YRTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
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
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A red Tamer becomes suspended on your turn → opponent Digimon -1000 DP.
    #[test]
    fn tamer_suspend_debuffs_opponent() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Koromon buried under a Digimon → its inherited reactor is live.
        g.players[0].battle.push(inst(1, &["BT12-003", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-YRT"])); // the red Tamer to suspend
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        // Drive a suspend of the Tamer via a tiny [Main] Digimon (Op::Suspend).
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendmon",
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &YR_TAMER, &OPP, &SUSPENDER]);
        g.players[0].battle.push(inst(3, &["T-SUS"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "5000 - 1000"
        );
    }
}
