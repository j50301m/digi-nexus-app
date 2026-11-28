//! BT9-068 Gaiomon（ガイオウモン） — Black/Red Digimon, Lv.6, DP 13000, play cost 13, Mega, [Dragonkin]/[X-Antibody],
//! Virus.
//! Digivolve: Black/Red Lv.5: Cost 5 (an OR line) + [Special Digivolution Condition] [Digivolve] 2
//!            from [BlackWarGreymon].
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [BlackWarGreymon]
//!         This card/Digimon is also treated as having [Greymon] in its name.
//!         ＜Security Attack +1＞＜Reboot＞
//!         [When Digivolving] If this Digimon has a black digivolution card, ＜De-Digivolve 1＞ 1 of
//!         your opponent's Digimon. If this Digimon has a red digivolution card, ＜Blitz＞.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_068::DEDIGIVOLVE_PICK;

/// Whether `iid`'s digivolution cards (under-stack, strictly below the top) contain a card whose
/// printed colours include `color`. A pure board read.
fn has_under_card_of_color(ctx: &Ctx, iid: Iid, color: Color) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| d.printed_colors().contains(&color))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if has_under_card_of_color(ctx, me.clone(), Color::Black)
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::DeDigivolve { iid, max: 1 }],
            move |ctx, _| blitz_if_red(ctx, me),
        ));
    }
    blitz_if_red(ctx, me)
}

fn blitz_if_red(ctx: &Ctx, me: Iid) -> RunResult {
    Ok(if has_under_card_of_color(ctx, me.clone(), Color::Red) {
        Outcome::Sequence(vec![Op::Blitz { attacker: me }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT9-068",
    name: "ガイオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // "BlackRed Lv.5: Cost 5" — an OR (a Black OR a Red Lv.5 source).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [BlackWarGreymon].
        DigivolveReq {
            name_exact: Some("ブラックウォーグレイモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::X_ANTIBODY],
    also_having: &["グレイモン"],
    properties: &[Property::SecurityAttack(1), Property::Reboot],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If this Digimon has a black digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. If this Digimon has a red digivolution card, ＜Blitz＞.",
            "【進化時】このデジモンの進化元に、黒のカードがあるとき、相手のデジモン1体を≪退化1≫。赤のカードがあるとき、≪進撃≫。",
            "【進化時】此數碼寶貝的進化元中，有黑色卡片時，將對方1隻數碼寶貝《退化1》。有紅色卡片時，《進擊》。",
            "【进化时】当此数码宝贝的进化源中存在黑色卡牌时，将对方的1只数码宝贝《退化1》。当进化源中存在红色卡牌时，《进击》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BWG: CardDef = CardDef {
        number: "T-BWG",
        name: "ブラックウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A red under-card (triggers the ＜Blitz＞ clause).
    static RED_UNDER: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The stack is `[OPP_TOP(under), OPP_UNDER(top)]` (Vec tail = the active top); §16-12 only peels a
    // Lv.4+ top, so OPP_UNDER (the peeled top) is Lv.5 over the Lv.4 form below it.
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with BOTH a black (BlackWarGreymon) and a red under-card: Q1857 — both
    // clauses are checked in order; positive memory offers no Blitz attack.
    #[test]
    fn both_black_and_red_under_apply_q1857() {
        let reg = Registry::new(vec![&CARD, &BWG, &RED_UNDER, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // Source = BlackWarGreymon (black) with a red under-card beneath it; Gaiomon digivolves on top.
        g.players[0].battle.push(inst(1, &["T-RED", "T-BWG"]));
        g.players[0].hand = vec!["BT9-068".into()];
        g.players[0].deck = vec!["T-BWG".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OTOP", "T-OUND"]));
        let mut e = Engine::new(g, &reg);
        // Digivolve Gaiomon onto BlackWarGreymon via the special [Digivolve] 2 from [BlackWarGreymon].
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Black under-card → ＜De-Digivolve 1＞ pick (the opponent Digimon iid 10).
        assert_eq!(r, StepResult::AwaitDecision, "de-digivolve pick");
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Opponent de-digivolved (lost its under-card).
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "opponent ＜De-Digivolve 1＞'d (black clause)"
        );
        assert_eq!(c.memory, 3);
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blitz),
            "the printed Blitz effect remains held"
        );
    }

    #[test]
    fn prints_security_attack_and_reboot() {
        // §2-3-4-4 / Q1856 family: having [Greymon] in name, never THE NAME [Greymon].
        assert!(
            CARD.also_having.contains(&"グレイモン") && !crate::test_name_is(&CARD, "グレイモン")
        );
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(CARD.properties.contains(&Property::Reboot));
    }

    #[test]
    fn blitz_after_crossing_memory_reads_completed_black_clause() {
        for (black, choice) in [(false, 0), (false, 1), (true, 0), (true, 1)] {
            let reg = Registry::new(vec![&CARD, &RED_UNDER, &BWG, &OPP_TOP, &OPP_UNDER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 1;
            g.next_iid = 50;
            g.players[0].battle.push(if black {
                inst(1, &[RED_UNDER.number, BWG.number])
            } else {
                inst(1, &[RED_UNDER.number])
            });
            if black {
                g.players[1]
                    .battle
                    .push(inst(10, &[OPP_TOP.number, OPP_UNDER.number]));
            }
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![RED_UNDER.number.into(); 2];
            g.players[1].security = vec![OPP_TOP.number.into(); 3];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            if black {
                assert_eq!(e.game().players[1].battle[0].stack().len(), 2);
                assert_eq!(
                    e.answer_choice(Answer::Iids(vec![10])),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    e.game().players[1].battle[0].stack(),
                    &[OPP_TOP.number.to_string()]
                );
                assert!(
                    e.game().players[1]
                        .trash
                        .iter()
                        .any(|c| c == OPP_UNDER.number)
                );
            }
            assert!(e.game().memory < 0);
            let DecisionKind::ChooseMode { labels, .. } = &e.decision().unwrap().kind else {
                panic!("expected Blitz choice");
            };
            assert_eq!(
                labels
                    .iter()
                    .map(|label| label.en.as_ref())
                    .collect::<Vec<_>>(),
                ["decline", "player"]
            );
            let mut e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(e.answer_choice(Answer::Number(choice)), StepResult::Idle);
            assert_eq!(
                e.committed().players[1].security.len(),
                3 - 2 * choice as usize
            );
            assert!(crate::has_keyword(e.committed(), &reg, 1, Property::Blitz));
        }
    }
}
