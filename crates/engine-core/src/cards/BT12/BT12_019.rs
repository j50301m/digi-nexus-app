//! BT12-019 Otamamon（オタマモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Amphibian], Virus.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, trash the bottom
//!            digivolution card of 1 of your opponent's Digimon.
//! Security: (none)
//!
//! References: §16-12.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_019::TRASH_PICK;

fn opponent_attacks_trash_bottom(ctx: &Ctx) -> RunResult {
    // [Opponent's Turn] — the broadcast already targets only the non-attacking side; honour the
    // bracket explicitly.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "your opponent's Digimon" = the opponent of the carrier's controller.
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
    number: "BT12-019",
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

    // A Lv.6 host carrying Otamamon as a digivolution card → its inherited box is live.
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
    // A stacked opponent Digimon (the trash target): bottom under-card + top.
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

    // [Opponent's Turn] opponent attacks → trash the bottom dv-card of a chosen opponent Digimon.
    #[test]
    fn opponent_attack_trashes_bottom_dv_card() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        // p0 carrier with Otamamon as a dv-card (inherited box live).
        g.players[0]
            .battle
            .push(inst(1, &["BT12-019", "T-HOST"], false));
        // p1 attacker AND a stacked p1 Digimon whose bottom card gets trashed.
        g.players[1].battle.push(inst(30, &["T-ATK"], false)); // attacker
        g.players[1]
            .battle
            .push(inst(31, &["T-UND", "T-ATK"], false)); // bottom = T-UND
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
            "the bottom dv-card (T-UND) was trashed"
        );
    }
}
