//! BT17-098 Hacker Pride.
//! option; yellow; play cost 3; level none; DP none.
//! Traits: Abadin Electronics.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Main] Reveal the top 3 cards of your deck. Add 1 card with [Pulsemon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.[Main] ＜Delay＞・By placing the top card of 1 of your level 4 or higher Digimon with [Pulsemon] in its text on top of your security stack, gain 2 memory.
//! Inherited:
//! None.
//! Security:
//! [Security] Reveal the top 3 cards of your deck. Add 1 card with [Pulsemon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_098::ADD_PULSEMON;
use crate::decision::prompt::catalog::bt17_098::DELAY_GATE;
use crate::decision::prompt::catalog::bt17_098::DELAY_PICK;
use crate::decision::prompt::catalog::bt17_098::PLACEMENT_GATE;

/// On-use `[Main]` / `[Security]`: reveal 3, add 1 [Pulsemon]-text to hand, rest → deck bottom, then
/// place this Option in the battle area.
fn reveal_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(
                ctx,
                &revealed,
                |candidate| crate::card_query::catalog::bt17_098::TEXT_PULSEMON.matches(candidate),
                &ADD_PULSEMON,
            )?;
            let mut ops = Vec::new();
            if let Some(offset) = chosen {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            ops.push(Op::PlaceThisOptionInBattle);
            Ok(Outcome::Sequence(ops))
        },
    ))
}

static DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY_GATE),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACEMENT_GATE),
        payment: CostPlan::One(CostPart::FieldTopToSecurity {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon().min_level(4))
                        .into_iter()
                        .filter(|iid| {
                            crate::card_query::catalog::bt17_098::TEXT_PULSEMON.matches_top(
                                ctx.game,
                                ctx.registry,
                                iid,
                            )
                        })
                        .collect()
                },
                prompt: &DELAY_PICK,
                auto_single: false,
            },
            bottom: false,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-098",
    name: "ハッカーの矜持",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ABADIN_ELECTRONICS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Reveal the top 3 cards of your deck. Add 1 card with [Pulsemon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中の「パルスモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方卡組最上面翻開3張卡片。將其中1張有記載「脈衝獸」的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【安防】翻开我方卡组最上方的3张卡牌。将其中1张记述有“脉冲兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，此卡牌置于战斗区。",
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with [Pulsemon] in its text among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の「パルスモン」の記述があるカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張有記載「脈衝獸」的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张记述有“脉冲兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・By placing the top card of 1 of your level 4 or higher Digimon with [Pulsemon] in its text on top of your security stack, gain 2 memory.",
                "【メイン】≪ディレイ≫・「パルスモン」の記述があるLv.4以上の自分のデジモンに重ねられているカードを上から1枚自分のセキュリティの上に置くことで、メモリー+2。",
                "【主要】《延遲》・將疊放在我方有記載「脈衝獸」Lv.4以上的數碼寶貝最上面的1張卡片放置在我方安全區上面，記憶體+2。",
                "【主要】《延迟》\n·可将重叠在我方记述有“脉冲兽”的Lv.4或更高等级的数码宝贝最上方的1张卡牌置于我方安防区最上方，并使内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [Pulsemon]-text Digimon (BT17-034 Bulkmon is in the static text list); use a real
    // registry card via its number so `has_pulsemon_in_text` matches.
    static PULSE4: CardDef = CardDef {
        number: "BT17-034", // a Lv.4 [Pulsemon]-text card per the static list
        name: "バルクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Pulsemon]-text card to be revealed and added — BT17-036 Boutmon is in the static text list
    // (a distinct number from CARD / PULSE4, so the test registry has no duplicate keys).
    static PULSE_DECK: CardDef = CardDef {
        number: "BT17-036",
        name: "バウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn predicate_self_check() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches(&CARD),
            "BT17-098 is a [Pulsemon]-text card"
        );
    }

    // A Yellow Digimon p0 controls so the Yellow Option meets its §4-22 colour requirement.
    static YELLOWMON: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Main]: reveal 3 (a [Pulsemon]-text card on top), add it to hand, rest → bottom, place self.
    #[test]
    fn main_reveals_adds_pulsemon_and_places_self() {
        let reg = Registry::new(vec![&CARD, &PULSE_DECK, &FILL, &YELLOWMON, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(9, &["T-YEL"])); // a Yellow Digimon (Option colour requirement)
        // deck top (Vec tail) = a [Pulsemon]-text card; under it two fillers.
        g.players[0].deck = vec![
            "T-UND".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "BT17-036".into(),
        ];
        g.players[0].hand = vec!["BT17-098".into()]; // the in-hand copy being used
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(e.game().players[0].deck, vec!["T-UND"]);
                    assert!(e.game().players[0].hand.is_empty());
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck,
            vec!["T-FILL", "T-FILL", "T-UND"],
            "rest goes below the original unrevealed prefix"
        );
        assert!(c.players[0].trash.is_empty());
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-098")),
            "the Option was placed in the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT17-036"),
            "the revealed [Pulsemon]-text card was added to the hand"
        );
    }

    // [Main]＜Delay＞: peel the top card of a Lv.4 [Pulsemon]-text Digimon to security; the under-card
    // SURVIVES on the field (Q2893); gain 2 memory; the Option is trashed (＜Delay＞ cost).
    #[test]
    fn delay_peels_top_to_security_keeps_under_and_gains_two() {
        let reg = Registry::new(vec![&CARD, &PULSE4, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 50;
        // The placed Option (entered a previous turn so the ＜Delay＞ is unlocked).
        g.players[0]
            .battle
            .push(inst(1, &["BT17-098"]).with_effect_placement());
        // A Lv.4 [Pulsemon]-text Digimon WITH an under-card.
        g.players[0].battle.push(inst(2, &["T-UND", "BT17-034"]));
        let before_sec = g.players[0].security.len();
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "the top card went to the security stack"
        );
        // The under-card SURVIVES as a Digimon (Q2893): iid 2 still on the field, top = the old under.
        let survivor = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("under-card survives");
        assert_eq!(
            survivor.stack_top().map(String::as_str),
            Some("T-UND"),
            "the card below became the new top (the Digimon de-formed, not removed)"
        );
        assert_eq!(c.memory - before_mem, 2, "gained 2 memory");
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT17-098"),
            "the ＜Delay＞ trashed the Option"
        );
    }

    #[test]
    fn declining_placement_keeps_the_paid_delay_trash() {
        let reg = Registry::new(vec![&CARD, &PULSE4, &UNDER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-098"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-UND", "BT17-034"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .expect("placement")
                .prompt
                .processing_label
                .as_ref()
                .or(e.decision().expect("placement").prompt.label.as_ref()),
            Some(PLACEMENT_GATE.text())
        );
        assert_eq!(e.game().players[0].trash, vec!["BT17-098"]);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let g = e.committed();
        assert_eq!(g.players[0].trash, vec!["BT17-098"]);
        assert_eq!(g.players[0].battle[0].stack(), &["T-UND", "BT17-034"]);
        assert!(g.players[0].security.is_empty());
        assert_eq!(g.memory, 5);
    }

    // REVERT-PROOF: a lone-card (no under) Lv.4 [Pulsemon]-text Digimon is NOT a legal target (Q2892).
    #[test]
    fn delay_no_target_without_under_card() {
        let reg = Registry::new(vec![&CARD, &PULSE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-098"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["BT17-034"])); // lone card → no top-card-to-security
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["BT17-098"]);
        assert_eq!(c.players[0].battle[0].stack(), &["BT17-034"]);
        assert!(c.players[0].security.is_empty());
        assert_eq!(
            c.memory, before_mem,
            "no eligible Digimon (Q2892) → no memory gained"
        );
    }

    // box2 [Security]: same reveal-3/add-1-[Pulsemon]/place-self body, via a security reveal.
    #[test]
    fn security_reveals_adds_pulsemon_and_places_self() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PULSE_DECK, &FILL, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        // The security stack's TOP is `BT17-098` itself; underneath it are 3 more cards to reveal
        // from the deck ("your deck" — the security owner's, p0's — top 3, unrelated to security).
        g.players[0].security = vec!["BT17-098".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "BT17-036".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert!(e.game().players[0].hand.is_empty());
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck, vec!["T-FILL", "T-FILL"]);
        assert!(c.players[0].trash.is_empty());
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-098")),
            "the security reveal placed this Option in the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT17-036"),
            "the revealed [Pulsemon]-text deck card was added to the hand"
        );
    }

    // Q2892 bars peeling a lone card, but Delay can still be paid.
    #[test]
    fn delay_declarable_without_an_under_card() {
        let reg = Registry::new(vec![&CARD, &PULSE4, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-098"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["BT17-034"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
        g.players[0].battle.push(inst(3, &["T-UND", "BT17-034"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. [Pulsemon] printed on a BURIED digivolution
    /// card is that card's text, so this card's gate does not see it; the same card on top does.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        let reg = Registry::new(vec![&CARD, &PULSE_DECK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-036", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-FILL", "BT17-036"]));
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                1
            ),
            "buried only — that text belongs to the digivolution card"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                2
            ),
            "the top prints it"
        );
    }
}
