//! BT13-003 Kyaromon（キャロモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is removed from your security stack, 1 of your
//!            Digimon gains ＜Jamming＞ for the turn.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_003::GRANT_PICK;

fn on_own_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "removed from YOUR security stack"
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Jamming,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT13-003",
    name: "キャロモン",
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
            "[Your Turn][Once Per Turn] When a card is removed from your security stack, 1 of your Digimon gains ＜Jamming＞ for the turn.",
            "【自分のターン】[ターンに1回]自分のセキュリティが減ったとき、このターンの間、自分のデジモン1体は≪ジャミング≫を得る。",
            "【我方回合】［每回合1次］我方安全區卡片減少時，在這個回合，我方1隻數碼寶貝獲得《干擾》。",
            "【我方的回合】[每回合1次]当我方的安防卡牌减少时，本回合中，我方的1只数码宝贝获得《干扰》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_own_security_removed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // An attacker that removes one of p0's security cards when it attacks the player.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] when a card is removed from your security (here: your own attack consumes a
    // security card via ＜Security Attack＞? No — security removal must be on YOUR security on your
    // turn. Use a self-removal: an effect-less direct check via TrashSecurityTop is not available;
    // instead drive a security removal by attacking the player on the OPPONENT's turn would be opp
    // turn. So model it directly: the host with Kyaromon as a dv-card on p0's turn, and remove a
    // security card with an own effect.) Here we trigger via an own-side TrashSecurityTop effect.
    static SELF_TRASH: CardDef = CardDef {
        number: "T-ST",
        name: "SelfTrashmon",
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
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn grants_jamming_on_own_security_removed() {
        let reg = Registry::new(vec![&CARD, &HOST, &SELF_TRASH, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 10;
        // p0's host carrying Kyaromon, plus the SelfTrashmon to remove a security card.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-003", "T-HOST"]));
        g.players[0].battle.push(stack_of(2, &["T-ST"]));
        g.players[0].security = vec!["T-HOST".into(), "T-HOST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "the chosen Digimon gained ＜Jamming＞ this turn"
        );
    }
}
