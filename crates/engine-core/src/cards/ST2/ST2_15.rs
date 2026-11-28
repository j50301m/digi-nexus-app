//! ST2-15 Kaiser Nail（カイザーネイル） — Blue Option, play cost 4.
//! Effect: [Main] Choose a Digimon digivolution card placed under 1 of your Digimon and
//!         play it as another Digimon without paying its memory cost.
//! Security: [Security] Activate this card's [Main] effect.
//! Inherited: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st2_15::PLAY_PROMPT;

fn kaiser_nail(ctx: &Ctx) -> RunResult {
    // (host iid, stack position) + the parallel card list shown to the player.
    let mut cands: Vec<(Iid, usize)> = Vec::new();

    for iid in ctx.all_digimons(Filter::your_digimon()) {
        let Some(inst) = ctx.game.instance(&iid) else {
            continue;
        };
        for (pos, d) in inst.under_cards(ctx.registry) {
            // "a **Digimon** digivolution card": the card CATEGORY must be Digimon
            // (§2-2-4 / §2-8). A Digi-Egg digivolution card (the buried Lv.2 base) is a
            // Digi-Egg card and is excluded — §4-3-1's "field Digi-Egg = Digimon" governs
            // an active card's combat treatment, NOT the category of a buried card here.
            if d.printed_card_type() == CardType::Digimon {
                cands.push((inst.iid(), pos));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let picked = ctx.for_play(
        ctx.controller,
        CardZone::Under,
        ctx.choose_under_locations_prompt(&cands, (1, 1), &PLAY_PROMPT),
    )?;
    let Some(selected) = picked.first().cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
        card: selected,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST2-15",
    name: "カイザーネイル",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose a Digimon digivolution card placed under 1 of your Digimon and play it as another Digimon without paying its memory cost.",
                "【メイン】自分のデジモン1体の進化元のデジモンカード1枚を選び、そのカードをコストを支払わずに別のデジモンとして登場させる。",
                "【主要】選擇我方1隻數碼寶貝進化元的數碼寶貝卡1張，在不耗費消耗值的情况下將該張卡片作為其他數碼寶貝登場。",
                "【主要】选择我方1只数码宝贝进化源中的1张数码宝贝卡牌，不支付费用将其作为另1只数码宝贝登场。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kaiser_nail(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| kaiser_nail(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The host Digimon (Blue ⇒ also satisfies the §4-22 colour requirement to use it).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The digivolution card under the host that gets replayed as a Digimon.
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn main_plays_an_under_card_as_a_new_free_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom so the use cost doesn't end the turn
        g.players[0].hand = vec!["ST2-15".into()];
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-UNDER".into(), "T-HOST".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // A single eligible under-card (index 0) is the forced pick.
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        // host keeps only its top; the under-card became a separate Digimon.
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(host.stack(), vec!["T-HOST"]);
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-UNDER".to_string()])
            .expect("Undermon replayed as a new Digimon");
        assert!(played.played_this_turn); // §7-1-2-1 summoning sickness
        assert!(!c.players[0].trash.iter().any(|x| x == "T-UNDER")); // played, not trashed
        assert_eq!(c.players[0].trash, vec!["ST2-15".to_string()]); // the option is trashed
    }

    // box #1 [Security]: checked on the opponent's attack, the same body reads the DEFENDER's own
    // Digimon ("your Digimon" = the security owner's) and replays one of their under-cards for free.
    #[test]
    fn security_plays_the_defenders_under_card_as_a_new_free_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-UNDER".into(), "T-HOST".into()]));
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-HOST".into()]));
        g.players[0].security = vec!["ST2-15".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-HOST".to_string()]),
            "the under-card left the defender's stack"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UNDER".to_string()]),
            "it entered the battle area as a new Digimon"
        );
        assert_eq!(c.memory, -3, "played for free");
    }
    #[test]
    fn source_selection_excludes_tamers_and_replays_the_exact_duplicate() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].hand = vec!["ST2-15".into()];
        g.players[0].deck = vec!["ST1-03".into(); 8];
        for (iid, stack) in [
            (1, vec!["ST2-03", "ST2-07"]),
            (2, vec!["ST2-03", "ST2-07"]),
            (3, vec!["ST2-03", "BT1-086"]),
        ] {
            g.players[0].battle.push(Instance::new(
                iid,
                stack.into_iter().map(str::to_owned).collect(),
            ));
        }
        g.players[1]
            .battle
            .push(Instance::new(4, vec!["ST2-03".into(), "ST2-07".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap().clone();
        match decision.kind.selection_kind() {
            DecisionKind::ChooseCards {
                options, locations, ..
            } => {
                assert_eq!(options, &["ST2-03", "ST2-03"]);
                assert_eq!(
                    locations,
                    &vec![
                        Some(crate::PickLocationData {
                            iid: 1,
                            position: Some(0)
                        }),
                        Some(crate::PickLocationData {
                            iid: 2,
                            position: Some(0)
                        })
                    ]
                );
            }
            other => panic!("unexpected decision: {other:?}"),
        }
        let saved = serde_json::to_string(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
        assert_eq!(
            serde_json::to_value(restored.decision()).unwrap(),
            serde_json::to_value(Some(&decision)).unwrap()
        );
        assert_eq!(
            restored.answer_choice(Answer::Indices(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            restored.decision().unwrap().prompt.source.as_deref(),
            Some("BT1-086")
        );
        assert_eq!(
            restored.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        let board = restored.committed();
        for iid in [1, 3] {
            assert_eq!(
                board.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap()
                    .stack()
                    .len(),
                2
            );
        }
        assert_eq!(board.players[1].battle[0].stack().len(), 2);
        assert_eq!(
            board.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            vec!["ST2-07"]
        );
        assert!(
            board.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST2-03"])
        );
    }

    #[test]
    fn a_tamer_currently_treated_as_a_digimon_is_a_legal_source_host() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].hand = vec!["ST2-15".into()];
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT13-008".into()]));
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["ST2-03".into(), "BT12-092".into()]));
        g.players[0]
            .battle
            .push(Instance::new(3, vec!["ST2-07".into()]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                ref other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseCards {
                options, locations, ..
            } => {
                assert_eq!(options, &["ST2-03"]);
                assert_eq!(locations[0].as_ref().unwrap().iid, 2);
            }
            other => panic!("unexpected decision: {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST2-03"])
        );
    }
}
