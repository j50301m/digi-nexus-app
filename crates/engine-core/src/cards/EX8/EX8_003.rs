//! EX8-003 Kokomon（チョコモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [When Attacking] [Once Per Turn] If you have other Digimon, 1 of your opponent's
//!            Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! References: §15-12, §17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_003::DEBUFF_PICK;

/// `[When Attacking][Once Per Turn]`: if you have another Digimon, give 1 opponent Digimon -2000 DP
/// for the turn.
fn when_attacking_debuff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have other Digimon" — a friendly field Digimon OTHER than the carrier.
    if ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -2000,
            duration: Duration::ThisTurn,
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX8-003",
    name: "チョコモン",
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
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If you have other Digimon, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】[ターンに1回]他の自分のデジモンがいるなら、ターン終了まで、相手のデジモン1体をDP-2000。",
            "【攻擊時】［每回合1次］若場上存在我方其他數碼寶貝，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】[每回合1次]若我方的场上存在其它数码宝贝，则直到回合结束为止，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Lv.3 carrier over Kokomon (the attacker).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Another friendly Digimon (satisfies "you have other Digimon").
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The opponent Digimon that gets debuffed.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g
    }

    // With another Digimon on board, the opponent Digimon loses 2000 DP for the turn (5000 → 3000).
    // Revert-sensitive: without the body no DP modifier is applied.
    #[test]
    fn debuffs_opponent_when_you_have_other_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &ALLY, &FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-003", "T-HOST"])); // Kokomon under the attacker
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // another Digimon → gate passes
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let dp = crate::effective_dp(c, &reg, 10);
        assert_eq!(
            dp, 3000,
            "the opponent Digimon lost 2000 DP for the turn (5000 → 3000)"
        );
    }

    // No OTHER Digimon (only the attacking carrier) → the gate fails, no debuff (revert-proof).
    #[test]
    fn no_debuff_without_other_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-003", "T-HOST"])); // only the carrier
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "no other Digimon → the opponent keeps its full DP"
        );
    }
}
