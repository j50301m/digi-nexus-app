//! ST20-09 MegaKabuterimon（アトラーカブテリモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Insectoid]/[ADVENTURE], Vaccine, rarity U.
//! Digivolve: (a) [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3
//!            (b) Green Lv.4: Cost 3
//! Effect: [On Play] [When Digivolving] 1 of your Digimon unsuspends. Then, for every 2 colors
//!         your Tamers with the [ADVENTURE] trait have, suspend 1 of your opponent's Digimon.
//!         [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of
//!         them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn.
//!         Then, 1 of your Digimon may attack.
//! Inherited: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!            Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! Security: (none)
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_09::SUSPEND_PICK;
use crate::decision::prompt::catalog::st20_09::UNSUSPEND_PICK;

fn unsuspend_then_scaled_suspend(ctx: &Ctx) -> RunResult {
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Unsuspend { iid: target }],
            |ctx, _| scaled_suspend(ctx),
        ));
    }
    scaled_suspend(ctx)
}

fn scaled_suspend(ctx: &Ctx) -> RunResult {
    let n = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |d| {
        adventure(d, &crate::card_query::catalog::st20_09::TRAIT_EXACT_1)
    }) / 2;
    let want = u8::try_from(n).unwrap_or(u8::MAX);
    if want == 0 {
        return Ok(Outcome::Nothing);
    }
    let targets =
        ctx.pick_digimons_prompt(Filter::opponent_digimon(), want, want, &SUSPEND_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Suspend { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST20-09",
    name: "アトラーカブテリモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Green],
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
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] 1 of your Digimon unsuspends. Then, for every 2 colors your Tamers with the [ADVENTURE] trait have, suspend 1 of your opponent's Digimon.",
                "【登場時】【進化時】自分のデジモン1体をアクティブにする。その後、特徴に「アドベンチャー」を持つ自分のテイマーの色2色ごとに、相手のデジモン1体をレストさせる。",
                "【登場時】【進化時】將我方1隻數碼寶貝置為活動狀態。之後，我方擁有「大冒險」特徵的馴獸師每有2種顏色，使對方1隻數碼寶貝休息。",
                "【登场时】【进化时】将我方的1只数码宝贝转换为活跃状态。此后，我方拥有“大冒险”特征的驯兽师每有2种颜色，将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「アドベンチャー」を持つなら、ターン終了まで、自分のデジモン1体は≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「大冒險」特徵，在回合結束前，我方1隻數碼寶貝獲得《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“大冒险”特征，则直到回合结束为止，我方的1只数码宝贝获得《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_then_scaled_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_then_scaled_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    adventure_ally_alliance_then_attack(
                        ctx,
                        &crate::card_query::catalog::st20_09::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    persistent: &[INHERITED_ALLIANCE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE4: CardDef = CardDef {
        number: "T-MINE4",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Two-colour [ADVENTURE] Tamers. ST20-12/13 (the real ADVENTURE Tamers) are authored in
    // parallel, so the colour-count tests use local stand-ins with the same shape.
    static TAMER_RG: CardDef = CardDef {
        number: "T-TRG",
        name: "Tamer RG",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Green],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static TAMER_YB: CardDef = CardDef {
        number: "T-TYB",
        name: "Tamer YB",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Black],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A two-colour Tamer WITHOUT the [ADVENTURE] trait — must contribute 0 to the count.
    static TAMER_PLAIN: CardDef = CardDef {
        number: "T-TPL",
        name: "Tamer Plain",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    // A cheap [ADVENTURE] Digimon whose PLAY drives the shared box (ST20-09's own box #2).
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };

    // box #1 [When Digivolving] (real drive): the same body off the printed Green Lv.4 cost-3 line.
    // MINE4 carries no [ADVENTURE] trait, so only ONE digivolve line matches (no mode choice).
    #[test]
    fn when_digivolving_unsuspends_then_suspends_scaled() {
        let reg = Registry::new(vec![&CARD, &MINE4, &FOE, &TAMER_RG, &TAMER_YB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &["T-MINE4"]),      // the digivolve source
            suspended(2, &["T-MINE4"]), // the only unsuspend candidate
            inst(3, &["T-TRG"]),
            inst(4, &["T-TYB"]), // 4 [ADVENTURE]-Tamer colours → N = 2
        ];
        g.players[0].hand = vec!["ST20-09".into()];
        g.players[0].deck = vec!["T-MINE4".into()]; // §8-1-3 draw
        g.players[1].battle = vec![inst(5, &["T-FOE"]), inst(6, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            let d = e.decision().unwrap();
            if d.prompt.label.as_ref() == Some(&SUSPEND_PICK) {
                assert!(
                    !e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .suspended,
                    "unsuspend resolves before choosing the opponent's targets"
                );
                r = e.answer_choice(Answer::Iids(vec![5, 6]));
            } else {
                r = e.answer_choice(Answer::Iids(vec![2]));
            }
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST20-09"),
            "the digivolve landed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "[When Digivolving] unsuspended the friendly Digimon"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.suspended),
            "and suspended N = 2 opponent Digimon"
        );
    }

    // box #2 [Your Turn][OPT] shared box (real drive): playing ANOTHER [ADVENTURE] Digimon grants
    // one of your Digimon ＜Alliance＞ for the turn.
    #[test]
    fn shared_box_grants_alliance_when_another_adventure_digimon_is_played() {
        let reg = Registry::new(vec![&CARD, &MINE4, &FOE, &ADV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["ST20-09"])]; // the carrier
        g.players[0].hand = vec!["T-ADV3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![1]), // ＜Alliance＞ onto the carrier
                Answer::Iids(vec![]),  // decline the optional "1 of your Digimon may attack"
            ],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Alliance),
            "the shared box granted ＜Alliance＞ for the turn"
        );
    }

    // 4 distinct colours across the [ADVENTURE] Tamers → N = 2: unsuspend the chosen friendly,
    // then suspend exactly 2 of the opponent's unsuspended Digimon (the third stays).
    #[test]
    fn unsuspends_then_suspends_scaled_by_adventure_tamer_colors() {
        let reg = Registry::new(vec![&CARD, &MINE4, &FOE, &TAMER_RG, &TAMER_YB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![
            suspended(2, &["T-MINE4"]),
            inst(3, &["T-TRG"]),
            inst(4, &["T-TYB"]),
        ];
        g.players[0].hand = vec!["ST20-09".into()];
        g.players[1].battle = vec![
            inst(5, &["T-FOE"]),
            inst(6, &["T-FOE"]),
            inst(7, &["T-FOE"]),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&UNSUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { min, max, .. }
                    if label.as_ref() == Some(&SUSPEND_PICK) =>
                {
                    assert_eq!((min, max), (2, 2), "1 suspend per 2 of the 4 colours");
                    e.answer_choice(Answer::Iids(vec![5, 6]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the chosen friendly Digimon unsuspended"
        );
        let susp = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .is_some_and(|i| i.suspended)
        };
        assert!(
            susp(5) && susp(6),
            "exactly the 2 chosen opponents suspended"
        );
        assert!(!susp(7), "the third opponent Digimon stays unsuspended");
    }

    // Box coverage: effect[2] `[Your Turn][OPT]` — playing an OTHER [ADVENTURE] Digimon
    // grants ＜Alliance＞ to one of your Digimon (the follow-up "may attack" is declined).
    #[test]
    fn adventure_ally_play_grants_alliance() {
        static ADV3: CardDef = CardDef {
            number: "T-ADV3",
            name: "Advthreemon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::ADVENTURE],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ADV3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["ST20-09"])];
        g.players[0].hand = vec!["T-ADV3".into()];
        g.players[1].security = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                // The trailing "1 of your Digimon may attack" gate — decline it.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the activation resolved");
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Alliance),
            "the [ADVENTURE] ally play granted ＜Alliance＞"
        );
    }

    // A non-[ADVENTURE] Tamer contributes 0 colours: only the unsuspend half runs, the
    // opponent's board is untouched (the [ADVENTURE] filter, unlike ST20-04's unfiltered count).
    #[test]
    fn non_adventure_tamer_colors_do_not_count() {
        let reg = Registry::new(vec![&CARD, &MINE4, &FOE, &TAMER_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![suspended(2, &["T-MINE4"]), inst(3, &["T-TPL"])];
        g.players[0].hand = vec!["ST20-09".into()];
        g.players[1].battle = vec![inst(5, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let mut suspend_pick_seen = false;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&SUSPEND_PICK) {
                suspend_pick_seen = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !suspend_pick_seen,
            "0 [ADVENTURE] colours → no suspend pick at all"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the unsuspend half still ran"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| !i.suspended),
            "the opponent's Digimon was not suspended"
        );
    }

    // Active friendly and rested opponent Digimon remain selectable; a two-color
    // [ADVENTURE] Tamer still limits the second choice to one target.
    #[test]
    fn active_friendly_and_rested_opponent_remain_targets() {
        let reg = Registry::new(vec![&CARD, &MINE4, &FOE, &TAMER_RG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(2, &["T-MINE4"]), inst(3, &["T-TRG"])];
        g.players[0].hand = vec!["ST20-09".into()];
        // Both opponent orientations are legal targets.
        g.players[1].battle = vec![inst(5, &["T-FOE"]), suspended(6, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let mut unsuspend_pick_seen = false;
        let mut suspend_options: Option<Vec<crate::Iid>> = None;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&UNSUSPEND_PICK) {
                unsuspend_pick_seen = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&SUSPEND_PICK) =>
                {
                    suspend_options = Some(options);
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            unsuspend_pick_seen,
            "active friendly remains an unsuspend target"
        );
        assert_eq!(
            suspend_options,
            Some(vec![5, 6]),
            "already-suspended opponents remain suspend candidates"
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the chosen opponent Digimon suspended"
        );
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    #[test]
    fn selection_b_both_target_choices_keep_same_states_and_scaled_count() {
        let plain = &crate::cards::card_st1_03::CARD;
        // TAMER_RG is the explicit two-color ADVENTURE Tamer fixture, so the count is exactly one.
        let registry = Registry::new(vec![&CARD, &TAMER_RG, plain]);
        for (unsuspend, suspend) in [(2, 10), (3, 11)] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
                selection_b_instance(4, &[TAMER_RG.number], false),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
            ];
            let mut engine = Engine::new(game, &registry);
            let (mut own, mut opp) = (false, false);
            selection_b_drive(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        own = true;
                        selection_b_options(d, &[2, 3, 100]);
                        Answer::Iids(vec![unsuspend])
                    } else if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        opp = true;
                        selection_b_options(d, &[10, 11]);
                        let DecisionKind::ChooseDigimon { min, max, .. } = d.kind.selection_kind()
                        else {
                            panic!("scaled choice")
                        };
                        assert_eq!((*min, *max), (1, 1));
                        Answer::Iids(vec![suspend])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(own && opp);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (unsuspend != 3))
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == (suspend == 11))
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10 && i.suspended)
            );
        }
    }
}
