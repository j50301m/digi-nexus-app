//! BT8-019 Zhuqiaomon（スーツェーモン） — Red Digimon, Lv.6, DP 13000, play cost 13, Mega, [Holy Bird]/[Four
//! Sovereigns], Virus.
//! Digivolve: Red Lv.5: Cost 5.
//! Effect: [When Digivolving] Your opponent chooses 1 of their Digimon. Delete all Digimon other than
//!         this Digimon and your opponent's chosen Digimon. For each Digimon deleted by this effect,
//!         gain 1 memory.
//!         [Your Turn] When an opponent's Digimon is deleted, this Digimon gains ＜Security Attack +1＞
//!         for the turn for each of your opponent's Digimon deleted.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1703, Q1704, Q1705, Q1706, Q1707, Q3827, §4-3-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_019::OPP_KEEP_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    // 1. The OPPONENT chooses 1 of THEIR battle-area Digimon to keep (Q1705: breeding excluded).
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    let chosen: Option<Iid> = if opp_digimon.is_empty() {
        None // Q1706: nothing to choose
    } else {
        ctx.pick_from_iids_for_prompt(opp, opp_digimon, 1, 1, &OPP_KEEP_PROMPT)?
            .into_iter()
            .next()
    };
    // 2. Delete ALL battle-area Digimon (both sides) except this Digimon and the chosen one.
    let deletes: Vec<Op> = Simultaneous::Delete {
        targets: ctx
            .all_digimons(Filter::any_digimon())
            .into_iter()
            .filter(|iid| *iid != me && Some(iid) != chosen.as_ref())
            .collect(),
    }
    .into_ops();
    if deletes.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // 3. Q1703 single timing: gain 1 memory per Digimon ACTUALLY deleted by this effect (a
    // prevented / immune target — Q1707 — does not count).
    Ok(Outcome::then_sequence(deletes, move |_ctx, applied| {
        let deleted = applied.deleted_count();
        Ok(if deleted == 0 {
            Outcome::Nothing
        } else {
            Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: deleted as i32,
            }])
        })
    }))
}

fn on_opponent_digimon_deleted(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] AND an OPPONENT's Digimon was deleted (require a Digimon as well as the opponent owner).
    if !ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && ctx.game.turn() == ctx.controller
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    // +1 firing per opponent deletion → grant SELF ＜Security Attack +1＞ for the turn (stacks).
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-019",
    name: "スーツェーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_BIRD,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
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
                "[When Digivolving] Your opponent chooses 1 of their Digimon. Delete all Digimon other than this Digimon and your opponent's chosen Digimon. For each Digimon deleted by this effect, gain 1 memory.",
                "【進化時】相手は、相手のデジモン1体を選ぶ。このデジモンと選んだ相手のデジモン以外のお互いのデジモン全てを消滅させる。この効果で消滅したデジモン1体ごとに、メモリー+1。",
                "【進化時】對方選擇1隻對方的數碼寶貝。除了此數碼寶貝和對方選擇的數碼寶貝以外，消滅雙方全數數碼寶貝。以此效果每消滅1隻數碼寶貝，記憶體+1。",
                "【进化时】对方选择其1只数码宝贝。消灭除此数码宝贝和对方所选择的数码宝贝以外的双方所有数码宝贝。每有1只数码宝贝因此效果而被消灭，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an opponent's Digimon is deleted, this Digimon gains ＜Security Attack +1＞ for the turn for each of your opponent's Digimon deleted.",
                "【自分のターン】相手のデジモンが消滅したとき、消滅した相手のデジモン1体ごとに、このターンの間、このデジモンは≪セキリィティアタック+1≫を得る。",
                "【我方回合】對方的數碼寶貝消滅時，每消滅1隻對方的數碼寶貝，在這個回合，此數碼寶貝獲得《安全區攻擊+1》。",
                "【我方的回合】当对方的数码宝贝被消灭时，对方每有1只数码宝贝被消灭，本回合中，此数码宝贝获得《安防攻击+1》效果。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opponent_digimon_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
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
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // box1: opponent keeps 1 of their Digimon; all OTHER Digimon (your ally + their other foe) are
    // deleted; gain 1 memory per deletion (here 2 deleted → +2 memory, Q1703 single timing).
    #[test]
    fn opponent_chooses_keep_then_delete_all_others_and_gain_memory() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE, &ALLY]);
        let mut g = base_game();
        g.memory = 8; // p0-side
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // Zhuqiaomon digivolve source
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // your OTHER Digimon → deleted
        g.players[0].hand = vec!["BT8-019".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // opponent keeps this
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // opponent's other → deleted
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            // The opponent (p1) is the chooser of which of THEIR Digimon to keep.
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert_eq!(
                        d.chooser, 1,
                        "the OPPONENT chooses which of their Digimon to keep"
                    );
                    e.answer_choice(Answer::Iids(vec![10])) // keep foe 10
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Survivors: Zhuqiaomon (iid 1) + the chosen foe (iid 10). The ally (2) and other foe (11) gone.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Zhuqiaomon survives (this Digimon)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "your other Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the chosen foe survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the other foe deleted"
        );
        // Net memory = the digivolve cost (−5) PLUS the effect's gain (+2 for 2 deletions, Q1703
        // single timing) = −3. (The §8-1-3 digivolve draw doesn't move memory.)
        assert_eq!(
            crate::memory_from(c, 0) - before,
            -5 + 2,
            "digivolve cost 5, then Q1703 +1 memory per Digimon deleted (2 here)"
        );
    }

    // Q1707 / Q3827's family: three targets, one of them can't be deleted by effects —
    // "for each Digimon deleted by this effect" counts the RESOLVED deletions (2), not the three
    // selected: +2 memory, not +3.
    #[test]
    fn memory_counts_only_the_digimon_actually_deleted() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &FOE, &ALLY, &IMMUNE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // Zhuqiaomon source
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // your other → deleted
        g.players[0].hand = vec!["BT8-019".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // the opponent keeps this
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // deleted
        g.players[1].battle.push(inst(12, &["T-IMM"], false)); // targeted, survives
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "your other Digimon deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the plain foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the immune foe was targeted but survives"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            -5 + 2,
            "digivolve cost 5, then +1 per Digimon ACTUALLY deleted (2, not 3)"
        );
    }

    // box1 Q1706: with NO opponent Digimon, opponent chooses nothing and all your OTHER Digimon are
    // deleted; gain 1 memory each.
    #[test]
    fn no_opponent_digimon_deletes_your_others() {
        let reg = Registry::new(vec![&CARD, &BASE, &ALLY]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // Zhuqiaomon source
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // your other → deleted
        g.players[0].hand = vec!["BT8-019".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        // p1 has NO Digimon.
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // No opponent Digimon → no keep-pick raised; just resolve.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Zhuqiaomon survives"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "your other Digimon deleted (Q1706)"
        );
        // Net = digivolve cost (−5) + the +1 for the single deletion = −4.
        assert_eq!(
            crate::memory_from(c, 0) - before,
            -5 + 1,
            "digivolve cost 5, then +1 memory for the 1 Digimon deleted"
        );
    }

    // box2 [Your Turn]: on your turn, when an opponent's Digimon is deleted (by a SEPARATE effect),
    // Zhuqiaomon gains ＜Security Attack +1＞ for the turn. A friendly attack that deletes a foe fires it.
    #[test]
    fn opponent_deletion_grants_self_security_attack() {
        let reg = Registry::new(vec![&CARD, &WEAK]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-019"], false)); // Zhuqiaomon (13000 attacker)
        g.players[1].battle.push(inst(10, &["T-WEAK"], true)); // 2000 suspended → deleted in battle
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Zhuqiaomon gained ＜Security Attack +1＞ for the turn on the opponent's deletion"
        );
    }

    // box2 negative: on the OPPONENT's turn the [Your Turn] gate is closed → no grant.
    #[test]
    fn no_grant_on_opponents_turn() {
        // Use an Option that deletes the opponent's own Digimon on the opponent's turn.
        static ZAP: CardDef = CardDef {
            number: "T-ZAP",
            name: "Zapmon",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    // The opponent (p1, the turn player) deletes one of THEIR OWN Digimon (iid 10).
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: _ctx.game.test_reference(10),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ZAP, &WEAK]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn (Zhuqiaomon's controller is p0)
        g.players[0].battle.push(inst(1, &["BT8-019"], false)); // Zhuqiaomon (observer)
        g.players[1].battle.push(inst(10, &["T-WEAK"], false)); // p1's own Digimon (deleted by ZAP)
        g.players[1].hand = vec!["T-ZAP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "p1's Digimon was deleted"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "no grant on the opponent's turn ([Your Turn] gate)"
        );
    }
}
