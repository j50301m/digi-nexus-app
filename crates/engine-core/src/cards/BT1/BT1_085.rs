//! BT1-085 Tai Kamiya（八神太一） — Red Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 or less memory, set your memory to 3.
//!         [Your Turn] All of your red Digimon with 4 or more digivolution cards gain
//!         ＜Security Attack +1＞ (This Digimon checks 1 additional security card).
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::cards::prelude::*;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // §6-2-1-1 turn-player-only emit already scopes "your turn"; gate on "2 or fewer memory".
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-085",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Your Turn] all of your red Digimon with >= 4 digivolution cards gain <Security A. +1>.
        active_at: ActiveAt::Top,
        scope: Scope::YourInstanceMatching(|d, inst| {
            d.is_digimon() && d.has_color(Color::Red) && inst.digivolution_len() >= 4
        }),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn has_sec_attack(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::collect_modifiers(g, reg, iid)
            .contains(&Modifier::Keyword(Property::SecurityAttack(1)))
    }

    // The grant lands ONLY on a red Digimon with ≥4 digivolution cards, on your turn.
    // (Revert `Scope::YourInstanceMatching` handling → no instance gets the keyword.)
    #[test]
    fn grants_sec_attack_to_red_with_four_digivolution_cards_only() {
        let reg = Registry::new(vec![&CARD, &RED, &BLUE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.players[0].battle.push(inst(1, &["BT1-085"])); // Tai (Tamer)
        // Red with 4 digivolution cards (stack of 5) → gains the keyword.
        g.players[0]
            .battle
            .push(inst(2, &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-RED"]));
        // Red with only 1 digivolution card → does NOT.
        g.players[0].battle.push(inst(3, &["T-FILL", "T-RED"]));
        // Blue with 4 digivolution cards → does NOT (wrong colour).
        g.players[0]
            .battle
            .push(inst(4, &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-BLUE"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::SecurityAttack(1),
            true,
        );
        assert!(has_sec_attack(&g, &reg, 2), "red + 4 digivolution cards");
        assert!(
            !has_sec_attack(&g, &reg, 3),
            "red but too few digivolution cards"
        );
        assert!(
            !has_sec_attack(&g, &reg, 4),
            "4 digivolution cards but blue"
        );

        // [Opponent's Turn]: the [Your Turn] grant is inactive.
        g.turn = 1;
        assert!(!has_sec_attack(&g, &reg, 2), "off-turn → no grant");
    }

    // [Start of Your Turn]: at 2 or less memory, memory is set to 3.
    #[test]
    fn start_of_your_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires entering Unsuspend
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-RED".into(), "T-RED".into()];
        g.players[0].battle.push(inst(1, &["BT1-085"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3, "1 memory ≤ 2 → set to 3");
    }

    // The same box is silent above 2 memory (it SETS to 3 — it must not pull memory back down).
    #[test]
    fn start_of_your_turn_silent_above_two_memory() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-RED".into(), "T-RED".into()];
        g.players[0].battle.push(inst(1, &["BT1-085"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 6, "6 memory > 2 → untouched");
    }

    // [Security]: the checked Tamer is played to p0's field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks, so p0's security is checked
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-RED"]));
        g.players[0].security = vec!["BT1-085".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT1-085".to_string()]),
            "Tai entered p0's field from the security check"
        );
        assert!(c.players[0].security.is_empty());
        assert!(!c.players[0].trash.iter().any(|x| x == "BT1-085"));
    }
}
