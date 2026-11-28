//! BT10-045 Kokuwamon（コクワモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Machine], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!            gain 1 memory.
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_when_winning(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WonBattle { winner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "When THIS Digimon deletes …" — only when the carrier IS the battle winner.
    if ctx.self_iid.clone() != Some(winner.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-045",
    name: "コクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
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
            "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, gain 1 memory.",
            "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
            "【我方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
            "【我方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_winning(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 5000-DP carrier over a buried Kokuwamon — wins the battle vs a weaker opponent.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Inherited [Your Turn]: the host (Kokuwamon buried) deletes a weaker opponent in battle → +1 memory.
    #[test]
    fn winning_battle_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // 5000 attacker over Kokuwamon attacks a suspended 3000 opponent → wins + deletes it.
        g.players[0].battle = vec![inst(1, &["BT10-045", "T-CAR"], false)];
        g.players[1].battle = vec![inst(20, &["T-WEAK"], true)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the weaker opponent was deleted in battle"
        );
        assert_eq!(
            c.memory, 1,
            "deleting an opponent in battle gained 1 memory"
        );
    }
}
