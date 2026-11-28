//! EX10-007 Greymon（グレイモン） — Digimon / Red·Black / Lv.4 / DP 4000 / play cost 4 / Champion / Virus / [Dinosaur].
//! Number: EX10-007 · Name: Greymon · Card Type: Digimon · Colour: Red, Black · Level: 4 · DP: 4000 ·
//!   Cost: 4 · Attribute: Virus · Form: Champion · Traits: [Dinosaur].
//! Digivolve:
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Agumon] in name: Cost 2
//!   (printed cost-area) Red/Black Lv.3: Cost 3  →  TWO single-colour OR lines (§4-24).
//! [Effect]
//!   ＜Raid＞ (When attacking, you may switch this attack to an unsuspended Digimon; §16-23.)
//!   [On Play] [When Digivolving] 1 Digimon gets +3000 DP until your opponent's turn ends.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5012, Q5013.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_007::DP_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 Digimon (either side, Q5012) gets +3000 DP until the
/// opponent's turn ends.
fn plus_3000_until_opp_turn(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 3000,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-007",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // SDC: Lv.3 w/[Agumon] in name: Cost 2 (name-contains + level, no colour).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("アグモン"),
            ..DigivolveReq::EMPTY
        },
        // Printed Red/Black Lv.3 cost-3 line → two mono-colour OR reqs.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] 1 Digimon gets +3000 DP until your opponent's turn ends.",
            "【登場時】【進化時】相手のターン終了まで、デジモン1体をDP+3000。",
            "【登場時】【進化時】在對方回合結束前，1隻數碼寶貝的DP值+3000。",
            "【登场时】【进化时】直到对方的回合结束为止，1只数码宝贝的DP+3000。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| plus_3000_until_opp_turn(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| plus_3000_until_opp_turn(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 [Agumon]-name source (the SDC line).
    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    // A Lv.3 NON-[Agumon] Blue source (fails BOTH the SDC name-line AND the Red/Black colour lines).
    static NOTAGU: CardDef = CardDef {
        number: "T-NA",
        name: "ベタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain opponent Digimon (the +3000 target for the Q5012 either-side check).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-007");
        assert_eq!(CARD.colors, &[Color::Red, Color::Black]);
        assert_eq!(CARD.level, 4);
        assert!(CARD.properties.contains(&Property::Raid), "＜Raid＞");
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "SDC [Agumon] + Red Lv.3 + Black Lv.3 (OR-split)"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name == Some("アグモン") && d.cost == 2 && d.level == Some(3))
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.colors == [Color::Red] && d.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.colors == [Color::Black] && d.cost == 3)
        );
        assert_eq!(CARD.persistent.len(), 1, "inherited [All Turns] +1000 DP");
        assert!(matches!(CARD.persistent[0].active_at, ActiveAt::Inherited));
    }

    // SDC: digivolves from a Lv.3 [Agumon]-name source for cost 2; a non-Agumon Blue Lv.3 can't
    // (fails both the name-line and the Red/Black colour lines).
    #[test]
    fn digivolves_from_agumon_name_line() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &NOTAGU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].battle.push(inst(2, &["T-NA"]));
        g.players[0].hand = vec!["EX10-007".into()];
        g.players[0].deck = vec!["T-HOST".into()]; // §8-1-3 bonus draw
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 2
                })
        );
    }

    // [On Play]: +3000 DP to an OPPONENT's Digimon (Q5012 either side) until the opponent's turn ends.
    #[test]
    fn on_play_grants_3000_to_either_side() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-007".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // an opponent Digimon (5000 DP)
        let base = crate::effective_dp(&g, &reg, 10);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "Q5012: an opponent Digimon is a legal target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            base + 3000,
            "the opponent Digimon gained +3000 DP"
        );
    }

    // box #1 [When Digivolving]: +3000 DP to a Digimon (either side), driven via a real digivolve.
    #[test]
    fn when_digivolving_grants_3000_to_either_side() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-AGU"])); // the digivolve source
        g.players[0].hand = vec!["EX10-007".into()];
        g.players[0].deck = vec!["T-AGU".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(10, &["T-FOE"])); // an opponent Digimon (5000 DP)
        let base = crate::effective_dp(&g, &reg, 10);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // AGUMON matches both the SDC [Agumon]-name line (cost 2) and the printed Red
                // Lv.3 line (cost 3) — pick the cheaper (index 0, sorted ascending).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the digivolve resolved");
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            base + 3000,
            "the opponent Digimon gained +3000 DP from [When Digivolving]"
        );
    }

    // Inherited [All Turns] +1000 DP: Greymon buried under a host adds +1000 to the carrier.
    #[test]
    fn inherited_grants_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX10-007", "T-HOST"])); // host 6000 + 1000 = 7000
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "carrier gains +1000 from Greymon inherited"
        );
    }
    #[test]
    fn security_played_greymon_uses_caster_deadline_for_either_recipient() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for target in [1, 10] {
                let game = witness::kaiser_game(owner, "EX10-007", "BT8-067");
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    witness::kaiser_play(&mut engine, &registry),
                    StepResult::AwaitDecision
                );
                let base = crate::effective_dp(engine.game(), &registry, target);
                assert_eq!(
                    witness::answer(&mut engine, &registry, Answer::Iids(vec![target])),
                    StepResult::Idle
                );
                assert_eq!(
                    crate::effective_dp(engine.game(), &registry, target),
                    base + 3000
                );
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert_eq!(
                    crate::effective_dp(engine.game(), &registry, target),
                    base,
                    "the caster's current opponent end applies to both recipients"
                );
            }
        }
    }
    #[test]
    fn own_play_greymon_control_uses_caster_upcoming_opponent_end_for_either_side() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            for target in [1, 10] {
                let mut game = witness::game(owner);
                game.memory = if owner == 0 { 10 } else { -10 };
                game.players[owner].battle = vec![witness::instance(1, &["ST1-03"])];
                game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
                game.players[owner].hand = vec!["EX10-007".into()];
                let mut engine = Engine::new(game, &registry);
                assert_eq!(
                    witness::act(
                        &mut engine,
                        &registry,
                        Action::PlayFromHand {
                            player: owner,
                            idx: 0
                        }
                    ),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    witness::answer(&mut engine, &registry, Answer::Iids(vec![target])),
                    StepResult::Idle
                );
                assert_eq!(crate::effective_dp(engine.game(), &registry, target), 5000);
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert_eq!(crate::effective_dp(engine.game(), &registry, target), 5000);
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert_eq!(crate::effective_dp(engine.game(), &registry, target), 2000);
            }
        }
    }
}
