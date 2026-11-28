//! BT11-050 Ninjamon（イガモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Champion, [Mutant], Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play a Tamer, suspend 1 of your opponent's Digimon.
//! Security: (none)
//!
//! - inherited box (`ActiveAt::Inherited`, `When::WhenTamerPlayed`, `[Your Turn][Once Per Turn]`):
//!   when YOU play a Tamer on YOUR turn → suspend 1 of your opponent's Digimon (a labeled pick,
//!   mandatory-as-available — forced when one target, skipped when the opponent has no Digimon). A
//!   digivolve-onto-Tamer is a digivolution (not a play), so it never emits `Event::TamerPlayed`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_050::SUSPEND_PICK;

fn inherited_tamer_play_suspend_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        // [Your Turn]: on your turn only.
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        // "When YOU play a Tamer" — the just-played Tamer is yours.
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        true
    })
}

fn inherited_tamer_play_suspend(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon → nothing to suspend
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-050",
    name: "イガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::MUTANT],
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
            "[Your Turn][Once Per Turn] When you play a Tamer, suspend 1 of your opponent's Digimon.",
            "【自分のターン】[ターンに1回]自分のテイマーが登場したとき、相手のデジモン1体をレストさせる。",
            "【我方回合】［每回合1次］我方馴獸師登場時，使對方1隻數碼寶貝休息。",
            "【我方的回合】[每回合1次]当我方的驯兽师登场时，将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                inherited_tamer_play_suspend_trigger,
            )),
            run: |ctx| inherited_tamer_play_suspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // inherited [Your Turn][OPT]: playing a Tamer (Ninjamon buried) suspends 1 opponent Digimon.
    #[test]
    fn inherited_tamer_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &TAMER, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        // a Lv.5 top over buried Ninjamon (inherited box live).
        g.players[0].battle.push(inst(1, &["BT11-050", "T-TOP"]));
        g.players[0].hand = vec!["T-TM".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
    }

    // No opponent Digimon → the inherited box is a no-op (nothing to suspend).
    #[test]
    fn inherited_no_opponent_digimon_is_noop() {
        let reg = Registry::new(vec![&CARD, &TAMER, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-050", "T-TOP"]));
        g.players[0].hand = vec!["T-TM".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no opponent Digimon → resolves with no pick"
        );
    }
}
