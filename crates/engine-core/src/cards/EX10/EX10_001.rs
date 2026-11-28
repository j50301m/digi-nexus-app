//! EX10-001 Flickmon（フリックモン） — Green Digi-Egg, Appmon / System / [Flick].
//! Number: EX10-001 · Name: Flickmon · Card Type: Digi-Egg · Colour: Green · Level: 2 · DP: — ·
//!   Cost: — · Attribute: System · Form: Appmon · Traits: [Flick].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When effects trash any of this Digimon's link cards, gain 1 memory.
//! [Security] (none)
//!
//! References: Q5006.

use crate::cards::prelude::*;

/// inherited `[Your Turn][OPT]`: when effects trash any of the host's link cards, gain 1 memory.
fn on_link_cards_trashed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // Subject-keyed self/host event — the engine only delivers it to the host this egg sits under,
    // so no host gate is needed (unlike the board-observer `AnyLinkCardsTrashed` half).
    if !matches!(ctx.event.clone(), Event::LinkCardsTrashed { .. }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-001",
    name: "フリックモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLICK],
    attribute: Attribute::System,
    form: Form::Appmon,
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
            "[Your Turn] [Once Per Turn] When effects trash any of this Digimon's link cards, gain 1 memory.",
            "【自分のターン】[ターンに1回]このデジモンのリンクカードが効果で破棄されたとき、メモリー+1。",
            "【我方回合】［每回合1次］此數碼寶貝的連線卡片因效果而被廢除時，記憶體+1。",
            "【我方的回合】[每回合1次]当此数码宝贝的链接卡牌因效果被丢弃时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::LinkCardsTrashed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_link_cards_trashed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Appmon link card (no effects of its own).
    static LINK: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes link-card index 0 off battle iid 1 (drives an effect trash).
    static LINK_TRASHER: CardDef = CardDef {
        number: "T-LTRASH",
        name: "LinkTrashermon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashLinkAt {
                            iid: ctx.game.test_reference(1),
                            index: 0,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The host Flickmon sits under.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-001");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "フリック"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
    }

    // NEW-1 self/host via the inherited box: an effect trashes the host's link on YOUR turn → the
    // buried Flickmon gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_own_turn_link_trash() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINK, &LINK_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        // Host with Flickmon buried under it, carrying a link card.
        let mut host = on_field(1, &["EX10-001", "T-HOST"]);
        *host.links_mut() = vec!["T-LINK".into()];
        g.players[0].battle.push(host);
        g.players[0].battle.push(on_field(2, &["T-LTRASH"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(host.links().is_empty(), "the link card was trashed");
        assert_eq!(c.memory, 1, "the inherited [Your Turn] box gained 1 memory");
    }

    // [Your Turn] gate: on the OPPONENT's turn the inherited box does not fire. Direct-body proof so
    // it's revert-sensitive to the turn gate.
    #[test]
    fn inherited_does_not_fire_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINK]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = 0)
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(on_field(1, &["EX10-001", "T-HOST"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-001".into()),
            0,
            crate::LiveEvent::LinkCardsTrashed { host: 1, owner: 0 },
            When::LinkCardsTrashed,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                on_link_cards_trashed(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no memory gain on the opponent's turn"
        );
    }
}
