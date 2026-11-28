//! ST16-05 Gotsumon（ゴツモン） — Purple Digimon, Lv.3, DP 4000, play cost 4, Rookie, [Rock], Data.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted in battle, delete the Digimon it battled.)
//!         [Your Turn] When this Digimon attacks an opponent's Digimon, lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §11-2-7-6, §16-13.

use crate::cards::prelude::*;

fn when_attacking_digimon(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn (explicit — A5 forced attacks still fire on
    // the forced Digimon's controller's turn).
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if matches!(
        ctx.event.clone(),
        Event::Attacking {
            target: AttackTarget::Digimon(_),
            ..
        }
    ) {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: -2,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST16-05",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ROCK],
    properties: &[Property::Retaliation],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon attacks an opponent's Digimon, lose 2 memory.",
            "【自分のターン】このデジモンが相手のデジモンにアタックしたとき、メモリー-2。",
            "【我方回合】此數碼寶貝攻擊對方的數碼寶貝時，記憶體-2。",
            "【我方的回合】当此数码宝贝攻击对方的数码宝贝时，内存值-2。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_digimon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A suspended low-DP opponent Digimon so a Digimon-target attack is legal and resolves cleanly.
    static SUSP: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn retaliation_is_a_printed_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST16-05"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn attacking_an_opponent_digimon_loses_2_memory() {
        let reg = Registry::new(vec![&CARD, &SUSP]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn (the controller)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // p0-signed: +3 on p0's side
        g.players[0].battle.push(stack_of(1, &["ST16-05"])); // 4000 beats the 1000 target
        g.players[1].battle.push({
            let mut i = stack_of(10, &["T-SUSP"]);
            i.suspended = true; // §11-2-7-1: a suspended Digimon is a legal target
            i
        });
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        // Controller (p0) lost 2 → p0-signed marker dropped by 2.
        assert_eq!(e.committed().memory, before - 2);
    }

    #[test]
    fn attacking_the_player_loses_no_memory() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST16-05"]));
        g.players[1].security = vec!["T-SEC".into()]; // a clean player attack
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            before,
            "attacked the player ⇒ no memory loss"
        );
    }
}
