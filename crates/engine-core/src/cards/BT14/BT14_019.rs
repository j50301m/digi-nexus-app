//! BT14-019 Otamamon（オタマモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Amphibian · Form Rookie · Attribute Virus
//! [Effect] (none)
//! [Inherited] [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, trash its
//!   bottom 2 digivolution cards.
//! [Security] (none)

use crate::cards::prelude::*;

fn opp_attack_trash_bottom2(ctx: &Ctx) -> RunResult {
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: attacker.clone(),
        count: Declared::Fixed(2),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-019",
    name: "オタマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AMPHIBIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn][Once Per Turn]",
            "【相手のターン】［ターンに1回］",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, trash its bottom 2 digivolution cards.",
            "【相手のターン】［ターンに1回］相手のデジモンがアタックしたとき、そのデジモンの進化元を下から2枚破棄する。",
            "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從下面廢除該數碼寶貝的進化元卡2張。",
            "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，丢弃该数码宝贝最下方的2张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| opp_attack_trash_bottom2(ctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATK_TOP: CardDef = CardDef {
        number: "T-ATKTOP",
        name: "AtkTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited: on the opponent's turn, when an opponent Digimon attacks, its bottom 2 dv-cards
    // are trashed.
    #[test]
    fn inherited_trashes_attacker_bottom_2() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ATK_TOP, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1's Digimon attacks
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // Otamamon as a digivolution card under p0's Lv.4 (its inherited box live).
        g.players[0].battle.push(inst(1, &["BT14-019", "T-CAR"]));
        // The p1 attacker has 2 digivolution cards (UNDER, UNDER) below its top.
        g.players[1]
            .battle
            .push(inst(30, &["T-UND", "T-UND", "T-ATKTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 30,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let atk = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .cloned()
            .unwrap();
        assert_eq!(
            atk.stack(),
            vec!["T-ATKTOP".to_string()],
            "both bottom dv-cards trashed"
        );
    }
}
