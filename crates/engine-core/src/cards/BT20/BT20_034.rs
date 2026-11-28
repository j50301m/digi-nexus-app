//! BT20-034 Boutmon（バウトモン） — Digimon / Yellow·Green (DUAL) / Lv.5 / DP 7000 / play cost 7 / Ultimate /
//!   Vaccine / [Beastkin]/[Abadin Electronics]/[SEEKERS].
//! Digivolve: Purple Lv.4: Cost 4 / Green Lv.4: Cost 4 (the digivolve-requirement colours are
//!   PURPLE/GREEN — a cross-colour DUAL, distinct from the card's yellow·green identity; §4-24 two
//!   single-colour OR lines, NEVER `colors:&[Purple,Green]`).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Pulsemon] in text or w/[SEEKERS] trait: Cost 3.
//! [Effect]
//!   ＜Fortitude＞
//!   [All Turns] When Tamer cards are placed in this Digimon's digivolution cards, 1 of your opponent's
//!     Digimon can't activate [When Digivolving] effects until the end of their turn.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their
//!     top security card.
//! [Security] (none)
//!
//! References: Q4333, Q4334-Q4338, Q4341, §16-27.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_034::RESTRICT_PICK;

/// `[All Turns]` `When::WhenUnderPlaced`: when a TAMER is placed in THIS Digimon's digivolution cards,
/// 1 opponent Digimon can't activate [When Digivolving] effects until the end of their turn.
fn tamer_under_placed_restrict(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // This carrier ("this Digimon's digivolution cards") AND the placed card is a TAMER.
    if ctx.self_iid.clone() != Some(host) || !tamer {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::WhenDigivolvingEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: this Digimon deleted an opponent's Digimon
/// in battle → trash the opponent's top security card.
fn inherited_battle_delete_trash_sec(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-034",
    name: "バウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: PURPLE/GREEN Lv.4 cost 4.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Pulsemon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[SEEKERS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
        crate::TypeTrait::SEEKERS,
    ],
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When Tamer cards are placed in this Digimon's digivolution cards, 1 of your opponent's Digimon can't activate [When Digivolving] effects until the end of their turn.",
                "【お互いのターン】このデジモンの進化元にテイマーカードが置かれたとき、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮しない。",
                "【雙方回合】馴獸師卡放置在此數碼寶貝的進化元時，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果。",
                "【双方的回合】当此数码宝贝的进化源中放置驯兽师卡牌时，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| tamer_under_placed_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_delete_trash_sec(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_lines_and_fortitude() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Pulsemon) && r.cost == 3),
            "[Pulsemon] in text Lv.4 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シーカーズ"] && r.cost == 3)
        );
        assert!(
            CARD.properties.contains(&Property::Fortitude),
            "＜Fortitude＞ printed"
        );
    }

    // [All Turns]: placing a TAMER in this Digimon's digivolution cards restricts an opponent Digimon
    // from activating [When Digivolving] effects. Driven through the PUBLIC engine path: a small
    // `[Main]` driver Digimon places the hand Tamer under Boutmon (iid 1) via
    // `Op::PlaceHandCardUnderAsDigivolution` (which emits `UnderPlaced { tamer: true }`), the engine
    // settles, and Boutmon's `When::WhenUnderPlaced` reactor restricts an opponent Digimon.
    #[test]
    fn tamer_under_placed_restricts_opponent() {
        // A driver Digimon whose `[Main]` effect places p0's hand Tamer (hand_index 0) under Boutmon
        // (iid 1) as a bottom digivolution card — the in-test stand-in for "an effect places a Tamer".
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlaceHandCardUnderAsDigivolution {
                                host: ctx.game.test_reference(1),
                                hand_index: 0,
                                bottom: true,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-034"])); // Boutmon (the host whose dvc grows)
        g.players[0].battle.push(inst(2, &["T-DRV"])); // the driver that places the Tamer
        g.players[0].hand = vec!["T-TAM".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The only decision is Boutmon's reactor pick of the opponent Digimon to restrict.
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        // The Tamer is now a digivolution card under Boutmon (the trigger condition was met).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack().iter().any(|s| s == "T-TAM")),
            "the Tamer was placed under Boutmon"
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "the Tamer-under-placed trigger restricted the opponent's Digimon"
        );
    }

    // Inherited [All Turns][OPT]: Boutmon buried under a winner → on a battle deletion of an opponent,
    // trash the opponent's top security card.
    #[test]
    fn inherited_trashes_opponent_security_on_battle_delete() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-034", "T-HOST"])); // Boutmon buried, 9000 winner on top
        let mut foe = inst(10, &["T-FOE"]); // weak (will be deleted)
        foe.suspended = true; // §11-1-2 a Digimon target must be suspended to be attacked
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security was trashed (2 → 1)"
        );
    }
}
