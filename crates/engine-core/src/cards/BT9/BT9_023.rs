//! BT9-023 KausGammamon（カウスガンマモン） — Blue Digimon, Lv.4, DP 6000, play cost 5, Champion, [Dragonkin], Data.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [Gammamon]
//!         [Your Turn] This Digimon can't be blocked.
//! Inherited: (none)
//! Security: (none)
//!
//! (Stats per the official Q&A oracle: DP 6000, Champion form, digivolves FROM Lv.3 — Champion =
//! Lv.4. The printed colour line is Blue cost-2 from a Lv.3.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT9-023",
    name: "カウスガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [Gammamon].
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    persistent: &[Persistent {
        // [Your Turn] This Digimon can't be blocked.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Unblockable)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Persistent(0)],
        id: "upper-passive",
        registrations: &[],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] This Digimon can't be blocked.",
            "【自分のターン】このデジモンはブロックされない。",
            "【我方回合】此數碼寶貝不會遭到格擋。",
            "【我方的回合】此数码宝贝不会被阻挡。",
        ),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAMMAMON: CardDef = CardDef {
        number: "T-GAM",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] unblockable: the opponent's eligible ＜Blocker＞ is never offered a block.
    #[test]
    fn unblockable_attacker_gets_no_block_decision() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT9-023"]));
        g.players[1].battle.push(stack_of(10, &["T-BLK"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle, // no block timing — straight to security check
        );
        let c = e.committed();
        let blk = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("blocker stays");
        assert!(!blk.suspended); // never blocked
        assert_eq!(c.players[1].security.len(), 0); // the one security card was checked
    }

    // [Your Turn] scope: the unblockable restriction is present on your turn, absent on the opponent's.
    #[test]
    fn unblockable_only_on_your_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["BT9-023"]));
        g.turn = 0;
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable))
        );
    }

    // X-evo: a [Gammamon] (any colour line) may digivolve into KausGammamon for cost 2 via the named line.
    #[test]
    fn x_evo_from_gammamon() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-GAM"]));
        g.players[0].hand = vec!["BT9-023".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
        );
        let d = e.decision().expect("original requirement choice");
        assert_eq!(d.prompt.intent, PickIntent::DigivolveCost);
        assert!(matches!(&d.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[1].en.contains("Gammamon")));
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
        let c = e.committed();
        let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            inst.stack_top().map(String::as_str),
            Some("BT9-023"),
            "digivolved into KausGammamon"
        );
    }
}
