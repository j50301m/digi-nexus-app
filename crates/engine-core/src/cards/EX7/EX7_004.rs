//! EX7-004 Fluffymon（フラフィモン） — Green Digi-Egg, Lv.2, In-Training, [Mini Bird][LIBERATOR].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Your Turn] [Once Per Turn] When this Digimon deletes your opponent's Digimon in
//!            battle, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[Your Turn][Once Per Turn]` (`When::WhenWinningBattle`, `ActiveAt::Inherited`): the
//!   `Event::WonBattle` self-trigger — subject-keyed to the surviving winner (the carrying Digimon),
//!   fired only on an ACTUAL battle deletion ("deletes … in battle"), so no `self_iid` gate is
//!   needed (the EX1-040 idiom). `[Your Turn]`: a blocker can win a battle on the opponent's turn —
//!   that does NOT trigger this (`ctx.game.turn() == ctx.controller`). Payoff = gain 1 memory
//!   (`Op::GainMemory { delta: 1 }`, controller-perspective). `[Once Per Turn]` is engine-keyed.

use crate::cards::prelude::*;

/// `[Your Turn][Once Per Turn]` `When::WhenWinningBattle`: this Digimon deleted an opponent's
/// Digimon in battle → gain 1 memory.
fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    // [Your Turn]: winning a battle on the opponent's turn does NOT trigger this.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-004",
    name: "フラフィモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINI_BIRD, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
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
            run: |ctx| inherited_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 carrier (Fluffymon buried) — the battle winner; DP 6000 beats the 3000 foe.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 3000-DP opponent Digimon — loses the battle and is deleted.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // On YOUR turn, the 6000 host (Fluffymon buried) attacks and deletes a suspended 3000 foe in
    // battle → gain 1 memory. Memory is p0-signed (positive = toward p0); a p0 gain moves it +1.
    // Reverting the [Your Turn] gate or the +1 flips the delta.
    #[test]
    fn gains_memory_on_battle_win_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX7-004", "T-HOST"], false));
        // A SUSPENDED opponent Digimon (a legal §11-2-7 attack target).
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted in battle"
        );
        // Gaining memory for p0 moves the p0-signed marker up by 1 (positive = toward p0).
        assert_eq!(
            c.memory,
            before + 1,
            "won the battle on your turn → gain 1 memory"
        );
    }

    // REVERT-PROOF [Your Turn] gate: winning a battle on the OPPONENT's turn gains no memory.
    #[test]
    fn no_memory_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD]);
        let no: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn → [Your Turn] gate off (p0 is the controller)
        g.next_iid = 40;
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-004".into()),
            0,
            crate::LiveEvent::WonBattle {
                winner: 1,
                loser_top: CardId::default(),
            },
            When::WhenWinningBattle,
            None,
            None,
            None,
            &no,
            0,
        );
        assert!(
            matches!(
                inherited_gain_memory(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no memory gain when the battle is won on the opponent's turn"
        );
    }
}
