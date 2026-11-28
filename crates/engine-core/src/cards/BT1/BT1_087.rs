//! BT1-087 T.K. Takaishi（高石タケル） — Yellow Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 or less memory, set your memory to 3.
//!         [On Play] Look at your security stack, then reveal 1 card in it and add it to your
//!         hand. If that card is yellow, trigger ＜Recovery +1 (Deck)＞. (Place the top card of
//!         your deck on top of your security stack.) Then shuffle your security stack.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Privately choose a security card, publicly reveal and add it, then read the selected
//! card's colour as a fixed reference. Recovery is not gated on successful addition.
//! The final shuffle remains independent.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_087::REVEAL_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) == 0 {
        return Ok(Outcome::Nothing); // nothing to reveal
    }
    let chosen =
        ctx.picked_zone_cards_prompt(CardZone::Security, CardFilter::any(), 1, 1, &REVEAL_PICK)?;
    let Some(picked) = chosen.first() else {
        return Ok(Outcome::Nothing);
    };
    let card = picked.card.clone();
    let index = picked.index;
    Ok(Outcome::then_sequence(
        vec![Op::RevealSecurityCard { player: p, index }],
        move |_ctx, _| {
            let card = card.clone();
            Ok(Outcome::then_sequence(
                vec![Op::MoveToHand {
                    player: p,
                    zone: CardZone::Security,
                    indices: vec![index],
                }],
                move |ctx, _| {
                    let shuffle = vec![Op::ShuffleSecurity { player: p }];
                    if ctx
                        .registry
                        .get(&card)
                        .is_some_and(|d| d.printed_colors().contains(&Color::Yellow))
                    {
                        Ok(Outcome::then_sequence(
                            vec![Op::ToSecurityFromDeck { player: p, n: 1 }],
                            move |_ctx, _| Ok(Outcome::Sequence(shuffle)),
                        ))
                    } else {
                        Ok(Outcome::Sequence(shuffle))
                    }
                },
            ))
        },
    ))
}

fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-087",
    name: "高石タケル",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Look at your security stack, then reveal 1 card in it and add it to your hand. If that card is yellow, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) Then shuffle your security stack.",
                "【登場時】自分のセキュリティの内容を全て確認して、その中の1枚をオープンして手札に加える。そのカードが黄のカードのとき、≪リカバリー+1《デッキ》≫（自分はデッキの上からカードを1枚セキュリティの上に置く）。その後、自分のセキュリティをシャッフルする。",
                "【登場時】確認我方安全區卡片全部的內容後，翻開其中1張加入手牌。該張卡片為黃色卡片時《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。之後，我方的安全區卡片將會洗牌。",
                "【登场时】确认我方所有的安防卡牌内容，翻开其中1张并加入手牌。当此卡牌为黄色卡牌时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 9,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKC: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Playing T.K. and revealing a YELLOW security card adds it to hand AND triggers
    // <Recovery +1> (deck top → security), keeping the security count whole, then shuffles.
    #[test]
    fn on_play_reveals_yellow_adds_to_hand_and_recovers() {
        let reg = Registry::new(vec![&CARD, &YEL, &RED, &DECKC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4; // afford T.K.
        g.players[0].hand = vec!["BT1-087".into()];
        g.players[0].security = vec!["T-RED".into(), "T-YEL".into()]; // pos 0 red, pos 1 yellow
        g.players[0].deck = vec!["T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Reveal the yellow card at security position 1.
        assert_eq!(e.answer_choice(Answer::Indices(vec![1])), StepResult::Idle);
        let public = e
            .events()
            .iter()
            .position(|event| {
                matches!(event,
                    ClientEvent::SecurityChecked { attack_id: None, player: 0, revealed }
                        if revealed.card.as_deref() == Some("T-YEL")
                )
            })
            .expect("selected identity is publicly disclosed");
        let moved = e
            .events()
            .iter()
            .position(|event| {
                matches!(
                    event,
                    ClientEvent::Moved {
                        from: Zone::Security,
                        to: Zone::Hand,
                        ..
                    }
                )
            })
            .unwrap();
        assert!(public < moved);
        assert!(
            !e.events().iter().any(|event| matches!(
                event,
                ClientEvent::EffectActivated {
                    timing: Some(EffectTiming::Security),
                    ..
                }
            )),
            "public disclosure must not activate the selected card's Security effect"
        );
        let c = e.committed();
        assert_eq!(
            c.memory, 0,
            "the synthetic security GainMemory did not execute"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YEL"),
            "yellow card added to hand"
        );
        // Started with 2 security; -1 (revealed) +1 (Recovery) = 2 again; deck consumed by Recovery.
        assert_eq!(
            c.players[0].security.len(),
            2,
            "Recovery restored the security count"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "deck top moved to security by Recovery"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_reveal_offers_the_whole_security_stack() {
        let reg = Registry::new(vec![&CARD, &YEL, &RED, &DECKC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].hand = vec!["BT1-087".into()];
        g.players[0].security = vec!["T-RED".into(), "T-YEL".into()];
        g.players[0].deck = vec!["T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["Cards[\"T-RED\", \"T-YEL\"] 1..1"]);
        assert_eq!(e.committed().players[0].deck, ["T-DECK"]);
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
        );
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box0 [Start of Your Turn]: p1 passes, opening p0's turn with memory already ≤2 (−3 on the
    // p0 axis) — the box sets it to 3.
    #[test]
    fn start_of_turn_sets_memory_to_3_when_low() {
        // `Action::Pass` (§6-5-1) always forces memory to exactly 3 on the receiving side, which
        // would make this box's own "≤2" gate a no-op — so cross the memory marker NATURALLY
        // instead, by having p1 overspend on a play: memory -1 (p1's side) + cost 3 = +2 (p0's
        // side, ≤2), ending p1's turn with that carried-over value (no forced reset).
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT1-087"]));
        g.players[1].hand = vec!["T-RED".into()]; // play cost 3
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.turn, 0,
            "memory crossed to p0's side — the turn handed over"
        );
        assert_eq!(crate::memory_from(c, 0), 3, "memory was set to 3");
    }

    // box2 [Security]: revealed off an attack, this Tamer plays itself for free.
    #[test]
    fn security_plays_itself_for_free() {
        let reg = Registry::new(vec![&CARD, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-RED"]));
        g.players[1].security = vec!["BT1-087".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty(), "checked");
        assert!(
            c.players[1].trash.is_empty(),
            "NOT trashed — played instead"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT1-087".to_string()]),
            "T.K. placed himself as a Tamer for free"
        );
    }
}
