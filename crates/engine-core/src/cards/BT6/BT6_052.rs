//! BT6-052 Entmon（エントモン） — Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Vegetation], Virus.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle and
//!         survives, unsuspend it.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §14.

use crate::cards::prelude::*;

fn when_winning_battle(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] — a blocker win on the opponent's turn doesn't fire it
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-052",
    name: "エントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle and survives, unsuspend it.",
            "【自分のターン】［ターンに1回］このデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。",
            "【我方回合】［每回合1次］此數碼寶貝在對戰中只消滅對方的數碼寶貝時，此數碼寶貝置為活動狀態。",
            "【我方的回合】[每回合1次]当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_winning_battle(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn]: Entmon (8000, suspends to attack) deletes a weaker suspended target in battle and
    // survives → it unsuspends itself.
    #[test]
    fn unsuspends_self_after_winning_battle() {
        let reg = Registry::new(vec![&CARD, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Entmon as its own top (entered earlier → can attack); a suspended 4000 target.
        g.players[0].battle.push(inst(1, &["BT6-052"], false));
        g.players[1].battle.push(inst(10, &["T-WEAK"], true));
        let mut e = Engine::new(g, &reg);
        // Entmon attacks: it suspends on declaring, wins (8000 > 4000), survives, then unsuspends.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "target deleted in battle"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Entmon unsuspended itself after the win"
        );
    }
}
