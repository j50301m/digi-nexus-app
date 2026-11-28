//! ST1-09 MetalGreymon（メタルグレイモン） — Red Digimon, Lv.5, DP 7000, play cost 7, [Cyborg].
//! Digivolve: cost 3 from Lv.4 Red.
//! Effect: (none)
//! Inherited: [Your Turn] When this Digimon is blocked, gain 3 memory.
//! Security: (none)
//!
//! The inherited effect lives on `ActiveAt::Inherited` (it applies while MetalGreymon
//! is a digivolution card under a higher Digimon). `[When this is blocked]` fires for
//! the **attacker** when a block switches the target (§12). `[Your Turn]` is gated by
//! `ctx.game.turn() == ctx.controller`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-09",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    // §8-1-2-1: digivolve from a Lv.4 Red Digimon for cost 3.
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon is blocked, gain 3 memory.",
            "【自分のターン】このデジモンがブロックされたとき、メモリーを+3する。",
            "【我方回合】此數碼寶貝遭到格擋時，記憶體+3。",
            "【我方的回合】当此数码宝贝被阻挡时，内存值+3。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenBlocked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.game.turn() == ctx.controller
            })),
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 3,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 red top so MetalGreymon can sit as an inherited card and still be the
    // attacker (DP 4000, low enough to lose to the blocker, irrelevant to the test).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // <Blocker> DP 5000.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_three_memory_when_blocked() {
        // p0 attacks with [MetalGreymon-inherited, Topmon-top]; p1 blocks → the
        // inherited [When this is blocked] gains 3 memory (memory ⇒ +3 from p0's view).
        let reg = Registry::new(vec![&CARD, &TOP, &BLOCKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, &["ST1-09", "T-TOP"]));
        g.players[1].battle.push(on_field(2, &["T-BLK"]));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block
        assert_eq!(e.committed().memory, 3); // gained 3 memory on block
    }

    // A Lv.4 Red base to digivolve MetalGreymon (Lv.5 Red, cost 3) from.
    static RED_LV4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolves_from_red_lv4_for_cost_three() {
        // §8-1: ST1-09 (Lv.5 Red, cost 3) digivolves from a Lv.4 Red base — the colored
        // line is satisfied, cost 3 is paid (−3 from p0's view), card stacks on top.
        let reg = Registry::new(vec![&CARD, &RED_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, &["T-R4"]));
        g.players[0].hand.push("ST1-09".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, -3); // cost 3 paid
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-R4", "ST1-09"]);
    }

    #[test]
    fn no_memory_when_not_blocked() {
        // Declining the block → no [When blocked] trigger → memory unchanged.
        let reg = Registry::new(vec![&CARD, &TOP, &BLOCKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, &["ST1-09", "T-TOP"]));
        g.players[1].battle.push(on_field(2, &["T-BLK"]));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // decline block
        assert_eq!(e.committed().memory, 0); // no block ⇒ no memory gain
    }
}
