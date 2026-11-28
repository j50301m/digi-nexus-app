//! BT12-080 Wisemon（ワイズモン） — Digimon / Purple,Black / Lv.5 / DP 6000 / play 6 / digivolve Purple/Black Lv.4: cost 4
//! Form: Ultimate · Attribute: Virus · Traits: [Wizard]
//! [Effect] [On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 purple or black
//!          Digimon card among them to your hand. Place the rest at the top or bottom of your deck in
//!          any order.
//! [Inherited] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!          the opponent to attack it instead.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_080::ADD_PICK;

/// "a purple or black Digimon card".
fn purple_or_black_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && (r.has_color(Color::Purple) || r.has_color(Color::Black))
}

fn reveal_add(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let chosen = pick_one_revealed_where(
                ctx,
                &ctx.revealed(&batch.clone()),
                purple_or_black_digimon,
                &ADD_PICK,
            )?;
            let Some(offset) = chosen else {
                return return_owned_revealed_top_or_bottom(ctx, batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                }],
                move |ctx, _| return_owned_revealed_top_or_bottom(ctx, batch),
            ))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT12-080",
    name: "ワイズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 purple or black Digimon card among them to your hand. Place the rest at the top or bottom of your deck in any order.",
            "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の紫か黒のデジモンカード1枚を手札に加える。残りは好きな順番でデッキの上か下だけに戻す。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張紫色或黑色數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組上面或下面。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中的1张紫色或黑色数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序仅放回到卡组最上方或最下方。",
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
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE5: CardDef = CardDef {
        number: "T-PU5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLACK_DIGI: CardDef = CardDef {
        number: "T-BD",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn two_single_colour_lines_and_inherited_blocker() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
    }

    // [On Play]: reveal 3 (BLACK_DIGI top, OTHER, PURPLE5) → add the black/purple Digimon, rest to bottom.
    #[test]
    fn on_play_adds_purple_or_black_digimon() {
        let reg = Registry::new(vec![&CARD, &BLACK_DIGI, &OTHER, &PURPLE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-080".into()];
        // top 3 = BLACK_DIGI (offset0), OTHER (offset1), PURPLE5 (offset2). Two candidates → a real pick.
        g.players[0].deck = vec!["T-PU5".into(), "T-OTH".into(), "T-BD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                    assert_eq!(roles.len(), 2);
                    e.answer_choice(Answer::RoleIndices(vec![
                        vec![],
                        (0..options.len()).collect(),
                    ]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // add BLACK_DIGI
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BD"),
            "added the black Digimon to hand"
        );
        // The other two went to the deck bottom (not the trash).
        assert!(c.players[0].trash.is_empty(), "rest go to deck, not trash");
    }

    // effect[1] [When Digivolving]: same reveal-add body, driven via digivolve.
    #[test]
    fn when_digivolving_adds_purple_or_black_digimon() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLACK_DIGI, &OTHER, &PURPLE5, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT12-080".into()];
        // Deck top→down: FILLER (consumed by the §8-1-3 digivolve draw), then the reveal-3 window.
        g.players[0].deck = vec![
            "T-PU5".into(),
            "T-OTH".into(),
            "T-BD".into(),
            "T-OTH".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                    assert_eq!(roles.len(), 2);
                    e.answer_choice(Answer::RoleIndices(vec![
                        vec![],
                        (0..options.len()).collect(),
                    ]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // add BLACK_DIGI
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BD"),
            "added the black Digimon to hand"
        );
    }

    // Inherited ＜Blocker＞ on the carrier.
    #[test]
    fn inherited_blocker_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT12-080", "T-TOP6"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
