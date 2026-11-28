//! BT8-024 Angemon（エンジェモン） — Blue/Yellow Digimon, Lv.4, DP 6000, play cost 5, Champion, [Angel], Vaccine.
//! Digivolve: Blue/Yellow Lv.3: Cost 3.
//! Effect: [Your Turn] When this Digimon would digivolve, if you have 3 or fewer security cards,
//!         ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)
//! Inherited: [When Attacking] If you have 3 or more security cards, return 1 of your opponent's
//!            level 3 Digimon to its owner's hand.
//! Security: (none)
//!
//! Q&A:
//!   Q1714 — "The effect triggers \"when this Digimon would digivolve,\" so it occurs after
//!     declaring the digivolution, but before paying the digivolution cost." The subject is THIS
//!     Digimon digivolving UPWARD, and the Recovery therefore lands before the §8-1-3 bonus draw.
//!
//! References: §15-8-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_024::RETURN_PROMPT;

// effect[0] [Your Turn] ＜Recovery +1 (Deck)＞ when THIS Digimon would digivolve with 3 or fewer
// security cards.
fn would_digivolve_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.turn() != p {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid) {
        return Ok(Outcome::Nothing); // "this Digimon" — not a DNA partner's source
    }
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing); // "if you have 3 or fewer security cards"
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

// inherited [When Attacking]: ≥3 security → return 1 opponent level-3 Digimon to the hand.
fn inherited_when_attacking_bounce(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let security = ctx.game.security_len(p);
    if security < 3 {
        return Ok(Outcome::Nothing); // "If you have 3 or more security cards"
    }
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &RETURN_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-024",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    form: Form::Champion,
    // "BlueYellow from Lv.3" — a 2-colour card's requirement satisfied by a Lv.3 source of EITHER
    // colour (§8-1-2-1 OR), so two single-colour lines (the ST10-04 convention).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 3 or more security cards, return 1 of your opponent's level 3 Digimon to its owner's hand.",
                "【アタック時】自分のセキュリティが3枚以上のとき、Lv.3の相手のデジモン1体を手札に戻す。",
                "【攻擊時】我方安全區有3張卡片以上時，將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【攻击时】当我方持有3张或更多的安防卡牌时，将对方1只Lv.3的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon would digivolve, if you have 3 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【自分のターン】このデジモンが進化するとき、自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【我方回合】此數碼寶貝進化時，若我方安全區有3張卡片以下，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【我方的回合】当此数码宝贝将要进化时，若我方持有的安防卡牌不多于3张，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_digivolve_recovery(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // What Angemon digivolves UP into (the subject of "when this Digimon would digivolve").
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A host Angemon sits under as a dig card (for the inherited [When Attacking]).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Q1714: the box belongs to THIS Angemon digivolving upward, and it resolves before the
    /// digivolution cost — so the Recovery takes the deck top BEFORE the §8-1-3 bonus draw does.
    #[test]
    fn recovery_when_this_angemon_digivolves_upward() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE5, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["T-B3", "BT8-024"])); // Angemon on top
        g.players[0].hand = vec!["T-B5".into()];
        g.players[0].security = vec!["T-B3".into(), "T-B3".into()]; // 2 ≤ 3
        // Deck top is the Vec tail: T-O4 (top), then T-O3, then the filler.
        g.players[0].deck = vec!["T-B3".into(), "T-O3".into(), "T-O4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "Recovery +1 added a security card"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-O4"),
            "Recovery took the deck top before the bonus draw could"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-O3"),
            "the §8-1-3 bonus draw then took the NEXT card"
        );
    }

    /// The subject is this Digimon digivolving, not a digivolution INTO it — playing Angemon on
    /// top of a Lv.3 must not recover.
    #[test]
    fn digivolving_into_angemon_recovers_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["T-B3"])); // blue Lv.3 source
        g.players[0].hand = vec!["BT8-024".into()];
        g.players[0].security = vec!["T-B3".into(), "T-B3".into()]; // 2 ≤ 3
        g.players[0].deck = vec!["T-B3".into(), "T-O3".into(), "T-O4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            2,
            "no Recovery — Angemon was the destination, not the digivolving Digimon"
        );
    }

    #[test]
    fn no_recovery_at_4_security() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE5, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["T-B3", "BT8-024"]));
        g.players[0].hand = vec!["T-B5".into()];
        g.players[0].security = vec!["T-B3".into(), "T-B3".into(), "T-B3".into(), "T-B3".into()]; // 4 > 3
        g.players[0].deck = vec!["T-B3".into(), "T-O3".into(), "T-O4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            4,
            "no Recovery at 4 security"
        );
    }

    #[test]
    fn inherited_when_attacking_bounces_level3_with_enough_security() {
        // Host over Angemon attacks; with ≥3 security a level-3 opponent is returned to hand.
        let reg = Registry::new(vec![&CARD, &HOST, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-024", "T-HOST"])); // Angemon as a dig card
        g.players[0].security = vec!["T-B3".into(), "T-B3".into(), "T-B3".into()]; // 3
        g.players[1].battle.push(stack_of(2, &["T-O3"])); // a level-3 opponent
        g.players[1].battle.push(stack_of(3, &["T-O4"])); // a level-4 (not a candidate)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "level-3 opponent bounced"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-O3".to_string()),
            "returned to its owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the level-4 stays"
        );
    }

    #[test]
    fn inherited_skipped_below_3_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT8-024", "T-HOST"]));
        g.players[0].security = vec!["T-B3".into(), "T-B3".into()]; // 2 < 3
        g.players[1].battle.push(stack_of(2, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        // Below 3 security ⇒ the inherited box returns Nothing (no decision), the attack resolves.
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "no bounce below 3 security"
        );
    }
}
