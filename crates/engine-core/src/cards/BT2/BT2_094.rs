//! BT2-094 Arctic Blizzard（アークティックブリザード） — Blue Option, play cost 2.
//! Effect: [Main] Choose 1 digivolution card of 1 of your opponent's Digimon and trash it. Then, 1
//!         of your Digimon gets +2000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to your hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_094::DP_PICK;
use crate::decision::prompt::catalog::bt2_094::TRASH_TARGET;

fn arctic_blizzard(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Choose 1 digivolution card of 1 of your opponent's Digimon and trash it." Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if !cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &TRASH_TARGET)?
            .first()
            .cloned()
    {
        // The engine builds the pick over the whole pile, face-down cards included (§4-3-2).
        ops.push(Op::TrashChosenDigivolution {
            iid: target,
            count: Declared::Fixed(1),
            digiburst: false,
            selected: None,
        });
    }
    if ops.is_empty() {
        return buff_own(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| buff_own(ctx)))
}

fn buff_own(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-094",
    name: "アークティックブリザード",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] Choose 1 digivolution card of 1 of your opponent's Digimon and trash it. Then, 1 of your Digimon gets +2000 DP for the turn.",
                "【メイン】相手のデジモン1体の進化元を、選んで1枚破棄する。その後、このターンの間、自分のデジモン1体のDPを+2000する。",
                "【主要】選擇並廢除1張對方1隻數碼寶貝的進化元卡。之後，在這個回合，我方1隻數碼寶貝的DP值+2000。",
                "【主要】选择并丢弃对方1只数码宝贝的1张进化源。此后，本回合中，我方1只数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| arctic_blizzard(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trash the opponent's digivolution card, then buff one of your Digimon +2000.
    #[test]
    fn main_trashes_digivolution_card_then_buffs() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // §4-22 blue source + the +2000 target
        g.players[0].hand = vec!["BT2-094".into()];
        g.players[1].battle.push(inst(10, &["T-EGG", "T-OPP"])); // has 1 digivolution card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10])) // the target opp Digimon
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        e.game().players[1].battle[0].stack(),
                        &["T-OPP".to_string()],
                        "the selected source was trashed before asking for a DP target"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the under-card
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target survives");
        assert_eq!(
            target.stack(),
            vec!["T-OPP".to_string()],
            "the Egg was trashed"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
        assert_eq!(crate::effective_dp(c, &reg, 1), 5000); // 3000 + 2000
    }

    // §4-7-9/10: a face-down digivolution card cannot be the chosen one, so a Digimon whose only
    // digivolution card is face-down is not a target — the effect goes straight to the DP step.
    // "Choose 1 digivolution card … and trash it" reaches a face-down card (§4-3-2): the holder
    // is a target, and its only digivolution card is the one chosen (forced, no question).
    #[test]
    fn a_face_down_card_can_be_the_chosen_one() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT2-094".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP"]).with_facedown_digivolution(vec!["T-EGG".into()]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut picks: Vec<Vec<crate::Iid>> = Vec::new();
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let first = options.first().copied().expect("a candidate");
                    picks.push(options);
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(
            picks,
            vec![vec![10], vec![1]],
            "the target pick, then the DP pick"
        );
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-EGG"),
            "the face-down card was trashed: {:?}",
            c.players[1].trash
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 5000);
    }

    // §4-7-9/10: with two digivolution cards, one face down, the chooser (who does not own the
    // pile) picks over a card back in its real position and may take it.
    #[test]
    fn a_face_down_card_is_offered_as_a_card_back_beside_a_named_one() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT2-094".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-SRC", "T-OPP"]).with_facedown_digivolution(vec!["T-EGG".into()]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut seen: Vec<(Vec<CardId>, Vec<bool>)> = Vec::new();
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let first = options.first().copied().expect("a candidate");
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                DecisionKind::ChooseCards {
                    options, hidden, ..
                } => {
                    seen.push((options, hidden));
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(
            seen,
            vec![(
                vec![HIDDEN_OPTION.to_string(), "T-SRC".to_string()],
                vec![true, false]
            )],
            "the face-down bottom card is a card back, the face-up one is named"
        );
        let c = e.committed();
        assert_eq!(c.players[1].trash, vec!["T-EGG".to_string()]);
    }

    // [Security]: adds this card to its owner's hand (and suppresses the trash).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // attacker
        g.players[1].security = vec!["BT2-094".into()]; // defender's only security card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT2-094")); // added to hand
        assert!(!c.players[1].trash.iter().any(|x| x == "BT2-094")); // not trashed
    }
}
