//! BT4-047 Rasielmon（ラジエルモン） — Yellow Digimon, Lv.6, DP 10000, play cost 10, Mega, [Throne], Vaccine.
//! Digivolve: cost 4 from a Lv.5 Yellow.
//! Effect: [When Digivolving] Trigger ＜Recovery +2 (Deck)＞. (Place the top 2 cards of your deck
//!         on top of your security stack.)
//!         [At End of Opponent's Turn] Trash the top card of your security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Recovery +2 (Deck)＞ = `Op::ToSecurityFromDeck { n: 2 }` (§16-6). The `[End of Opponent's
//! Turn]` box is `When::EndOfOpponentTurn` (N2, fired for the non-turn player = Rasielmon's
//! controller) and trashes the controller's OWN security top via `Op::TrashSecurityTop`. Q1206:
//! trashing your own security is NOT taking an attack, so an empty stack does NOT lose the game.
//! Q1207: the trashed card's `[Security]` effects do NOT activate (the card sets no
//! `security_effects_on_effect_trash`, so `TrashSecurityTop` trashes silently). Q1208: multiple
//! Rasielmon each fire their own box ⇒ multiple security cards trashed (each instance triggers).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-047",
    name: "ラジエルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::THRONE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trigger ＜Recovery +2 (Deck)＞. (Place the top 2 cards of your deck on top of your security stack.)",
                "【進化時】≪リカバリー+2《デッキ》≫（自分のデッキの上からカードを2枚セキュリティの上に置く）",
                "【進化時】《復活+2《卡組》》（從我方卡組最上面取2張卡片放在安全區上）",
                "【进化时】《恢复+2〈卡组〉》（将我方卡组最上方的2张卡牌置于安防区最上方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[At End of Opponent's Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[At End of Opponent's Turn] Trash the top card of your security stack.",
                "【相手のターン終了時】自分のセキュリティを上から1枚破棄する。",
                "【對方回合結束時】從我方安全區最上面廢除1張卡片。",
                "【对方的回合结束时】丢弃我方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_recovers_two_to_security() {
        let reg = Registry::new(vec![&CARD, &BASE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].battle.push(stack_of(1, &["T-Y5"]));
        g.players[0].hand = vec!["BT4-047".into()];
        // §8-1-3 digivolve draws 1, then Recovery +2 needs 2 more = seed 3.
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            ),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            2,
            "<Recovery +2 (Deck)> placed 2 cards on top of security"
        );
    }

    #[test]
    fn end_of_opponent_turn_trashes_own_security_top() {
        let reg = Registry::new(vec![&CARD, &BASE, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (relative to p0)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // §6-6-4 postpone so AdvancePhase ends the turn cleanly
        g.players[0].battle.push(stack_of(1, &["T-Y5", "BT4-047"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "the top security card was trashed at end of opponent's turn"
        );
        assert_eq!(e.committed().players[0].trash.len(), 1);
    }

    #[test]
    fn end_of_opponent_turn_empty_security_does_not_lose() {
        // Q1206: trashing your own (empty) security is not taking an attack — the game continues.
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["T-Y5", "BT4-047"]));
        g.players[0].security = vec![]; // empty
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1)); // still on the field
    }
}
