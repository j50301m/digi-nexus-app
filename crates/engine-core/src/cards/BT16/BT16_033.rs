//! BT16-033 Harpymon（ハーピモン） — Digimon / Yellow,Red / Lv.4 / DP 5000 / play 5 /
//!   digivolve Yellow,Red 3 from Lv.3 (cost 3) / Armor Form / Free / [Mythical Beast].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Hawkmon]: Cost 2
//!   ＜Armor Purge＞
//!   [Your Turn] When this Digimon checks your opponent's security stack, if you have 3 or more
//!     security cards, gain 1 memory. If you have 2 or fewer, ＜Recovery +1 (Deck)＞.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2629, §16-19, §16-6, §2-3-1-2, §4-22.

use crate::cards::prelude::*;

fn on_security_checked(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityChecked { attacker, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Self-scoped: this effect belongs to the checking Digimon (Q2629 — if it already left, the
    // self-trigger no longer matches and nothing fires).
    if ctx.self_iid.clone() != Some(attacker) {
        return Ok(Outcome::Nothing);
    }
    // "if YOU have 3 or more security cards" — the controller's OWN security stack.
    let own_security = ctx.game.security_len(ctx.controller);
    if own_security >= 3 {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    } else {
        // ≤2 → ＜Recovery +1 (Deck)＞.
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT16-033",
    name: "ハーピモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Hawkmon]: Cost 2 (exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ホークモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon checks your opponent's security stack, if you have 3 or more security cards, gain 1 memory. If you have 2 or fewer, ＜Recovery +1 (Deck)＞.",
            "【自分のターン】このデジモンが相手のセキュリティをチェックしたとき、自分のセキュリティが3枚以上なら、メモリー+1。自分のセキュリティが2枚以下なら、≪リカバリー+1《デッキ》≫。",
            "【我方回合】此數碼寶貝確認對方的安全區時，若我方安全區卡片有3張以上，記憶體+1。若我方安全區卡片在2張以下，《復活+1《卡組》》。",
            "【我方的回合】当此数码宝贝判定对方的安防卡牌时，若我方持有3张或更多的安防卡牌，则内存值+1。若我方持有的安防卡牌不多于2张，则《恢复+1〈卡组〉》。",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityChecked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_security_checked(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEC_FILLER: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] checking the opponent's security with 3+ own security → gain 1 memory.
    #[test]
    fn three_plus_own_security_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-033"])); // Harpymon attacker
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // 3 own security
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 1, "3+ own security → gained 1 memory");
    }

    // [Your Turn] checking with ≤2 own security → ＜Recovery +1 (Deck)＞ (top deck card to security).
    #[test]
    fn two_or_fewer_own_security_recovers() {
        let reg = Registry::new(vec![&CARD, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-033"]));
        g.players[0].security = vec!["T-SEC".into()]; // 1 own security (≤2)
        g.players[0].deck = vec!["T-SEC".into()]; // a card to recover
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1＞ added a card to own security"
        );
        assert_eq!(c.memory, 0, "no memory gained on the ≤2 branch");
    }
    #[test]
    fn recovery_is_complete_before_the_security_battle_prevention_question() {
        static HIGH: CardDef = CardDef {
            number: "T-HIGH-68",
            name: "High security",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(20000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SEC_FILLER, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &[SEC_FILLER.number, CARD.number]));
        g.players[0].security = vec![SEC_FILLER.number.into()];
        g.players[0].deck = vec![SEC_FILLER.number.into()];
        g.players[1].security = vec![HIGH.number.into()];
        let action = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
        assert_eq!(
            e.game().players[0].security.len(),
            2,
            "recover before Armor Purge/battle death"
        );
        assert!(e.game().players[0].deck.is_empty());
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert!(e.committed().players[0].battle.is_empty());
        assert_eq!(e.committed().players[0].security.len(), 2);
        assert_eq!(
            e.committed().players[1].trash,
            vec![HIGH.number.to_string()]
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("ホークモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 2);
    }
}
