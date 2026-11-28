//! BT5-006 Gigimon（ギギモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: [Your Turn][Once Per Turn] When one of your other Digimon is deleted, this Digimon gets
//!         +2000 DP for the turn.
//! Inherited: (none — a Digi-Egg's printed effect IS its inherited effect)
//! Security: (none)
//!
//! References: Q1283, §17.

use crate::cards::prelude::*;

fn on_other_deleted(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-006",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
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
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your other Digimon is deleted, this Digimon gets +2000 DP for the turn.",
            "【自分のターン】［ターンに1回］他の自分のデジモンが消滅したとき、このターンの間、このデジモンのDPを+2000する。",
            "【我方回合】［每回合1次］我方其他數碼寶貝消滅時，在這個回合，此數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，本回合中，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_other_deleted(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VIC",
        name: "Victimmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A no-color Option that deletes 1 of YOUR OWN Digimon (to fire the reactor on your turn).
    fn self_delete(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static SAC: CardDef = CardDef {
        number: "T-SAC",
        name: "Sacmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| self_delete(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn buffs_carrier_when_other_friendly_deleted() {
        let reg = Registry::new(vec![&CARD, &TOP, &VICTIM, &SAC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT5-006", "T-TOP"])); // the carrier
        g.players[0].battle.push(inst(2, &["T-VIC"])); // the OTHER Digimon to delete
        g.players[0].hand = vec!["T-SAC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "victim deleted"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "carrier +2000 from the reactor"
        );
    }
}
