//! BT12-023 Gekomon（ゲコモン） — Blue Digimon, Lv.4, DP 5000, play cost 4, Champion, [Amphibian], Virus.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, trash the bottom
//!            digivolution card of 1 of your opponent's Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_023::TRASH_PICK;

fn opponent_attacks_trash_bottom(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?.first() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
            iid: iid.clone(),
            count: Declared::Fixed(1),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT12-023",
    name: "ゲコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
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
            "【相手のターン】[ターンに1回]",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, trash the bottom digivolution card of 1 of your opponent's Digimon.",
            "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、相手のデジモン1体の進化元を下から1枚破棄する。",
            "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOpponentAttacks,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1, // [Once Per Turn]
            condition: None,
            run: |ctx| opponent_attacks_trash_bottom(ctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn opponent_attack_trashes_bottom_dv_card() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT12-023", "T-HOST"], false));
        g.players[1].battle.push(inst(30, &["T-ATK"], false));
        g.players[1]
            .battle
            .push(inst(31, &["T-UND", "T-ATK"], false));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![31])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 31)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-ATK".to_string()],
            "the bottom dv-card was trashed"
        );
    }
}
