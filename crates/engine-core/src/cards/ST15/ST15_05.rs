//! ST15-05 ToyAgumon（トイアグモン） — Black Digimon, Lv.3, DP 4000, play cost 4, Rookie, [Puppet], Vaccine.
//! Digivolve: black Lv.2 cost 0.
//! Effect: ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//!         [Your Turn] When this Digimon attacks a player, lose 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §11-2-7-6.

use crate::cards::prelude::*;

fn when_attacking_player(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn (explicit, not relying on the self-attack
    // invariant — A5 forced attacks still fire on the forced Digimon's controller's turn).
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if matches!(
        ctx.event.clone(),
        Event::Attacking {
            target: AttackTarget::Player,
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
    number: "ST15-05",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Blocker],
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
            "[Your Turn] When this Digimon attacks a player, lose 2 memory.",
            "【自分のターン】このデジモンがプレイヤーにアタックしたとき、メモリー-2。",
            "【我方回合】此數碼寶貝攻擊玩家時，記憶體-2。",
            "【我方的回合】当此数码宝贝攻击玩家时，内存值-2。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_player(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A suspended low-DP opponent Digimon so a Digimon-target attack resolves cleanly.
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn blocker_is_a_printed_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST15-05"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn attacking_the_player_loses_2_memory() {
        let reg = Registry::new(vec![&CARD, &OPT]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn (the controller)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // p0-signed: +3 on p0's side
        g.players[0].battle.push(stack_of(1, &["ST15-05"]));
        g.players[1].security = vec!["T-OPT".into()]; // a clean player attack
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        // Controller (p0) lost 2 → p0-signed marker dropped by 2.
        assert_eq!(e.committed().memory, before - 2);
    }

    #[test]
    fn attacking_a_digimon_loses_no_memory() {
        let reg = Registry::new(vec![&CARD, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST15-05"])); // 4000 beats the 1000 target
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
        assert_eq!(
            e.committed().memory,
            before,
            "attacked a Digimon ⇒ no memory loss"
        );
    }
}
