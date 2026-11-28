//! BT6-102 Tropical Venom（トロピカルヴェノム） — Green Option, play cost 0.
//! Effect: [Main] 1 of your opponent's Digimon gains "[On Deletion] Lose 2 memory" until the end of
//!         their next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): a mandatory labeled pick of 1 OPPONENT Digimon →
//!   `Op::GrantEffect` installs effect[1] (the granted `[On Deletion]` body) onto it. "Until the end
//!   of THEIR next turn" = relative to the holder (the opponent) → `Duration::UntilEndOfYourNextTurn`
//!   (the holder's own next turn). No opponent Digimon ⇒ nothing happens.
//! - effect[1] `[On Deletion]` `ActiveAt::Granted` — the GRANTED body (never live as a printed
//!   effect, `Granted` sentinel). On the recipient's deletion, ITS controller loses 2 memory:
//!   `Op::GainMemory { player: ctx.controller, delta: -2 }`. In a granted effect `ctx.controller` is
//!   the RECIPIENT's owner (BT5-091 idiom) — here the opponent — so the opponent loses 2 (Q1488: the
//!   opponent losing 2 means YOU gain 2).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_102::GRANT_PICK;

fn main_grant(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "BT6-102".to_string(),
        effect_idx: 1, // the granted [On Deletion] body below
        // "until the end of THEIR next turn" — the holder is the opponent, so its OWN next turn.
        expires: Duration::UntilEndOfYourNextTurn,
    }]))
}

// Granted [On Deletion] body: the recipient's controller loses 2 memory. `ctx.controller` is the
// recipient's owner (the opponent), so the opponent loses 2 (Q1488 — you gain 2).
fn granted_lose_two(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-102",
    name: "トロピカルヴェノム",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(0),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your opponent's Digimon gains \"[On Deletion] Lose 2 memory\" until the end of their next turn.",
                "【メイン】次の相手のターン終了時まで、相手のデジモン1体に「【消滅時】メモリーを-2する」の効果を与える。",
                "【主要】在下一個對方回合結束前，造成對方1隻數碼寶貝「【消滅時】記憶體-2」的效果。",
                "【主要】直到下个对方的回合结束时为止，给与对方的1只数码宝贝“【消灭时】内存值-2”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Lose 2 memory",
                "【消滅時】メモリーを-2する",
                "【消滅時】記憶體-2",
                "【消灭时】内存值-2",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_lose_two(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: grant an opponent's Digimon the [On Deletion] body.
    #[test]
    fn main_grants_on_deletion_to_opponent() {
        // §4-22: a green Option needs a green field Digimon/Tamer to be USED — give p0 one
        // (the colour source; MINE is green) or `UseOption` silently no-ops.
        let reg = Registry::new(vec![&CARD, &OPP, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-102".into()];
        g.players[0].battle.push(stack_of(1, &["T-MINE"])); // green colour source for §4-22
        g.players[1].battle.push(stack_of(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("alive");
        assert!(
            opp.installed()
                .iter()
                .any(|i| i.source == "BT6-102" && i.effect_idx == 1),
            "the granted [On Deletion] is installed"
        );
    }

    // The granted [On Deletion]: when that opponent's Digimon is deleted, the opponent loses 2
    // memory (Q1488 — you gain 2; in the engine's signed-memory model the controller-relative memory
    // moves toward the active player by +2).
    #[test]
    fn deletion_loses_opponent_two_memory() {
        let reg = Registry::new(vec![&CARD, &OPP, &MINE]);
        let mut g = Game::new();
        g.turn = 0; // your turn; you attack
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        // Your big Digimon (9000) attacks the opponent's suspended 3000, carrying the granted body.
        let mut opp = stack_of(20, &["T-OPP"]);
        opp.suspended = true;
        opp.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT6-102".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilEndOfYourNextTurn,
        });
        g.players[1].battle.push(opp);
        g.players[0].battle.push(stack_of(1, &["T-MINE"])); // 9000 attacker
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent's Digimon died"
        );
        // Memory is stored from the turn player's (p0's) perspective: the opponent losing 2 moves
        // memory +2 toward p0.
        assert_eq!(
            c.memory,
            before + 2,
            "opponent lost 2 memory (you gained 2)"
        );
    }
}
