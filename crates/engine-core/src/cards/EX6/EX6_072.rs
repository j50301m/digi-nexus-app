//! EX6-072 Mega Digimon Assembly!（究極合成デジモンへの結合！） — Option / White / play cost 4.
//! [Effect]
//!   While your opponent has a level 6 or higher Digimon, you may ignore this card's color
//!     requirements.
//!   [Main] 1 of your level 6 Digimon and 1 card in the hand may DNA digivolve into a level 7 Digimon
//!     card in the hand.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Return 1 level 6 or higher Digimon card from your trash to the hand. Then,
//!   add this card to the hand.
//! Q&A (Mar. 28, 2024):
//!   Q3822 — the [Main] DNA digivolve CANNOT ignore the requirements specified for DNA digivolution:
//!     the Lv.7 target's [DNA Digivolution] req must be met by the chosen field Lv.6 Digimon + the hand
//!     material (it is a real §8-2 DNA digivolve, only initiated by this Option).
//!
//! Main uses normal mixed-source DNA and pays the selected line after Would processing.
//! Security completes the return before adding this card to hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_072::GROUP_HAND_CARD;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_072::GROUP_LV6_DIGIMON;

use crate::decision::prompt::catalog::ex6_072::DNA_GATE;
use crate::decision::prompt::catalog::ex6_072::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex6_072::SEC_RETURN_PICK;

/// `color_waiver`: while the OPPONENT has a level 6-or-higher Digimon in play.
fn opponent_has_lv6_plus(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.is_level_at_least(6))
    })
}

/// `[Main]`: 1 field Lv.6 Digimon + 1 hand card may DNA digivolve into a Lv.7 Digimon card in hand.
fn main_dna_into_hand_lv7(ctx: &ActivationCtx) -> RunResult {
    // Your field Lv.6 Digimon (the field sources).
    let field_lv6: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                == 6
        })
        .collect();
    // Lv.7 Digimon hand cards with a DnaReq (the DNA targets).
    let lv7_targets: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, card)| {
            ctx.registry.get(card).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(7)
                    && !d.dna().is_empty()
            })
        })
        .map(|(index, _)| index)
        .collect();
    let plan_exists = lv7_targets.iter().any(|&target| {
        field_lv6.iter().any(|field| {
            (0..ctx.game.own_hand().len()).any(|hand| {
                ctx.mixed_dna_from_hand_available(
                    target,
                    [DnaSource::Field(field.clone()), DnaSource::Hand(hand)],
                )
            })
        })
    });
    if !plan_exists {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: the Lv.7 hand target + the field Lv.6 (left slot) + the hand material
        // (right slot, a zone material). The `valid` predicate keeps only (target, field, hand)
        // triples that satisfy a DnaReq, and the window itself bars picking the target card's own
        // hand position as the material.
        let target_cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && d.printed_level().equal_to(7)
                        && !d.dna().is_empty()
                })
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let hand_cands: Vec<DnaSourceCand> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .map(|(i, c)| DnaSourceCand::Zone {
                zone: CardZone::Hand,
                index: i,
                card: c.clone(),
            })
            .collect();
        let set_ok = |target: usize, a: &DnaSourceCand, b: &DnaSourceCand| -> bool {
            let DnaSourceCand::Field(field) = a else {
                return false;
            };
            let &DnaSourceCand::Zone {
                index: hand,
                zone: CardZone::Hand,
                ..
            } = b
            else {
                return false;
            };
            target_cands.get(target).is_some_and(|(target, _)| {
                ctx.mixed_dna_from_hand_available(
                    *target,
                    [DnaSource::Field(field.clone()), DnaSource::Hand(hand)],
                )
            })
        };
        let Some(choice) = ctx.pick_dna_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: target_cands.clone(),
            },
            DnaSourceSlots::Slots {
                slots: [
                    field_lv6.into_iter().map(DnaSourceCand::Field).collect(),
                    hand_cands,
                ],
                headings: [GROUP_LV6_DIGIMON.clone(), GROUP_HAND_CARD.clone()],
            },
            Some(&set_ok),
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let [
            DnaPickedSource::Field(field_source),
            DnaPickedSource::Zone {
                zone: CardZone::Hand,
                index: hand_idx,
            },
        ] = choice.sources
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(_) = target_cands.iter().find(|(i, _)| *i == choice.target_idx) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolveMixedZone {
            hand_index: choice.target_idx,
            sources: [DnaSource::Field(field_source), DnaSource::Hand(hand_idx)],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Security]`: return 1 Lv.6-or-higher Digimon card from your trash to the hand, then add this card
/// to the hand.
fn security_return_then_add(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let filter = CardFilter::any().card_type(CardType::Digimon).min_level(6);
    let picks = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Trash,
        filter,
        1,
        1,
        &SEC_RETURN_PICK,
    )?;
    if let Some(&idx) = picks.first() {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Trash,
            indices: vec![idx],
        });
    }
    // "Then, add this card to the hand." (the revealed security card itself).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-072",
    name: "究極合成デジモンへの結合！",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    color_waiver: Some(opponent_has_lv6_plus),
    effect_texts: &[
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
                "[Main] 1 of your level 6 Digimon and 1 card in the hand may DNA digivolve into a level 7 Digimon card in the hand.",
                "【メイン】Lv.6の自分のデジモン1体と手札のカード1枚で、手札のLv.7のデジモンカードにジョグレス進化できる。",
                "【主要】可將我方1隻Lv.6的數碼寶貝和1張手牌中的卡片合體進化成手牌中Lv.7的數碼寶貝卡。",
                "【主要】可以将我方1只Lv.6的数码宝贝和手牌中的1张卡牌，合步进化成手牌中Lv.7的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Return 1 level 6 or higher Digimon card from your trash to the hand. Then, add this card to the hand.",
                "【セキュリティ】自分のトラッシュから、Lv.6以上のデジモンカード1枚を手札に戻す。その後、このカードを手札に加える。",
                "【安全區】從我方廢卡區中，將1張Lv.6以上的數碼寶貝卡放回手牌。之後，將這張卡片加入手牌。",
                "【安防】从我方的废弃区中，将1张Lv.6或更高等级的数码宝贝卡牌放回到手牌中。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_dna_into_hand_lv7(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_return_then_add(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A field Yellow Lv.6 DNA source.
    static YELLOW6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yellow6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A hand Green Lv.6 DNA material.
    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A nonzero DNA line distinguishes normal payment from Blast's fee waiver.
    static LV7: CardDef = CardDef {
        number: "T-L7",
        name: "Lv7mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(16),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            cost: 3,
        }],
        ..CardDef::EMPTY
    };
    // An opponent Lv.6 Digimon (drives the colour waiver).
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 Digimon in the trash (the [Security] return target).
    static TRASH6: CardDef = CardDef {
        number: "T-TR6",
        name: "Trash6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // colour waiver: the white option is usable (legal) only while the OPPONENT has a Lv.6+ Digimon.
    #[test]
    fn color_waiver_needs_opponent_lv6() {
        let reg = Registry::new(vec![&CARD, &YELLOW6, &GREEN6, &LV7, &OPP6, &OPP4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-Y6"]));
        g.players[0].hand = vec!["EX6-072".into(), "T-G6".into(), "T-L7".into()];
        // No opponent Lv.6+ → the white option can't be used (no white field card either).
        g.players[1].battle.push(inst(10, &["T-O4"])); // only a Lv.4
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "no opponent Lv.6+ → the white colour requirement isn't waived"
        );
        // Add an opponent Lv.6 → the waiver activates → the option is usable.
        g.players[1].battle.push(inst(11, &["T-O6"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "opponent Lv.6 present → the white colour requirement is waived"
        );
    }

    // [Main]: a field Yellow Lv.6 + a hand Green Lv.6 DNA digivolve into the hand Lv.7 target.
    #[test]
    fn main_dna_digivolves_field_and_hand_into_hand_lv7() {
        let reg = Registry::new(vec![&CARD, &YELLOW6, &GREEN6, &LV7, &OPP6, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-Y6"])); // field Lv.6 source
        g.players[0].hand = vec!["EX6-072".into(), "T-G6".into(), "T-L7".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-2-3 draw
        g.players[1].battle.push(inst(10, &["T-O6"])); // opponent Lv.6 (waiver + a legal board)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one DNA window: the Lv.7 target + the field Yellow Lv.6 + the hand Green.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-L7",
                    &["T-Y6", "T-G6"],
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                // Resolve pending effects in their default order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "Option 4 + normal DNA 3");
        // The Lv.7 sits on a merged stack fusing the field Yellow Lv.6 + the hand Green Lv.6.
        let ucm = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-L7"));
        assert!(
            ucm.is_some_and(
                |i| i.stack().iter().any(|s| s == "T-Y6") && i.stack().iter().any(|s| s == "T-G6")
            ),
            "the Lv.7 fused the field Yellow Lv.6 + the hand Green Lv.6"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-L7"),
            "the Lv.7 left the hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-G6"),
            "the hand material left the hand"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the field Lv.6 was consumed as a source"
        );
    }

    // [Security]: return a Lv.6 Digimon from trash to hand, then add this card to hand.
    #[test]
    fn security_returns_lv6_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &TRASH6, &OPP4, &FILL]);
        let mut g = base();
        g.turn = 1; // opponent's turn; the attack triggers p0's security check
        g.phase = Phase::Main;
        g.memory = -3; // p0-signed memory: p1 (the turn player) has +3 → it can attack
        g.players[1].battle.push(inst(1, &["T-O4"])); // the attacker
        g.players[0].security = vec![SecCard::down("EX6-072".into())];
        g.players[0].trash = vec!["T-TR6".into(), "T-FILL".into()]; // a Lv.6 (returnable) + a Lv.3 (not)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|c| c == "T-TR6"),
                        "the Lv.6 is a candidate"
                    );
                    assert!(
                        !options.iter().any(|c| c == "T-FILL"),
                        "the Lv.3 is not a candidate"
                    );
                    let idx = options.iter().position(|c| c == "T-TR6").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                // Resolve pending effects in their default order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TR6"),
            "the Lv.6 was returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TR6"),
            "…and left the trash"
        );
        // "Then, add this card to the hand" — the security card itself.
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX6-072"),
            "the option added itself to hand"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security card left the stack"
        );
    }
}
