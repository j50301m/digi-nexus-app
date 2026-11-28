//! BT5-003 Pickmon（ピックモン） — Yellow Digi-Egg, Lv.2, In-Training, [Minor].
//! Effect: [When Attacking] If you have 3 or more Digimon in play, 1 of your opponent's Digimon
//!         gets -1000 DP for the turn.
//! Inherited: (none — a Digi-Egg's printed effect IS its inherited effect)
//! Security: (none)
//!
//! Inherited `[When Attacking]` (`ActiveAt::Inherited`): live while Pickmon sits under the
//! attacking Digimon. Q1282 — the carrier (the Digimon this card is part of) counts toward the
//! "3 or more"; `ctx.all_digimons(Filter::your_digimon())` already includes the carrier, so the
//! `>= 3` gate is naturally inclusive. When the gate holds, a labeled pick of 1 opponent Digimon
//! takes -1000 DP for the turn (`Op::ModifyDp`). No candidate ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_003::DP_PICK;

fn when_attacking(ctx: &Ctx) -> RunResult {
    // "If you have 3 or more Digimon in play" — Q1282: the carrier counts (all_digimons includes it).
    if ctx.all_digimons(Filter::your_digimon()).len() < 3 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-003",
    name: "ピックモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 3 or more Digimon in play, 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【アタック時】自分のデジモンが3体以上いるとき、このターンの間、相手のデジモン1体のDPを-1000する。",
            "【攻擊時】場上存在3隻我方的數碼寶貝時，在這個回合，對方1隻數碼寶貝的DP值-1000。",
            "【攻击时】当我方场上存在3只或更多的数码宝贝时，本回合中，对方1只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn debuffs_foe_with_three_friendly_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Carrier (Pickmon under Topmon) + 2 more = 3 friendly Digimon (Q1282: carrier counts).
        g.players[0].battle.push(inst(1, &["BT5-003", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-TOP"]));
        g.players[0].battle.push(inst(3, &["T-TOP"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "5000 - 1000"
        );
    }

    #[test]
    fn no_debuff_with_fewer_than_three() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Only the carrier + 1 = 2 friendly Digimon.
        g.players[0].battle.push(inst(1, &["BT5-003", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-TOP"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "gate not met"
        );
    }
}
