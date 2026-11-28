//! BT8-072 DemiDevimon（ピコデビモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Evil], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Tamer card among them to your hand,
//!         and trash 1 purple Digimon card among them. Place the remaining cards at the bottom of
//!         your deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt8_072::GROUP_TAMER;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt8_072::GROUP_PURPLE_DIGIMON;

use crate::decision::prompt::catalog::bt8_072::ADD_TAMER;
use crate::decision::prompt::catalog::bt8_072::TRASH_PURPLE;

use crate::decision::prompt::catalog::bt8_072::REVEAL_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let groups = vec![
                // Group A → hand: a Tamer card.
                RevealGroup {
                    label: GroupLabel::Text(GROUP_TAMER.clone()),
                    eligible: revealed_offsets_where(&reveal, |d| d.card_type() == CardType::Tamer),
                    min: 1,
                    max: 1,
                },
                // Group B → trash: a PURPLE Digimon card (Q1758: only purple Digimon are eligible).
                RevealGroup {
                    label: GroupLabel::Text(GROUP_PURPLE_DIGIMON.clone()),
                    eligible: revealed_offsets_where(&reveal, |d| {
                        d.card_type() == CardType::Digimon
                            && d.printed_colors().contains(&Color::Purple)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let roles = groups
                .into_iter()
                .zip([ADD_TAMER.clone(), TRASH_PURPLE.clone()])
                .map(|(group, label)| RevealRoleSpec {
                    label,
                    groups: vec![group],
                })
                .collect();
            let chosen = ctx.pick_roles_from_revealed_prompt(&reveal, roles, &REVEAL_PROMPT)?;
            let tamer = chosen.first().cloned().unwrap_or_default();
            let purple = chosen.get(1).cloned().unwrap_or_default();
            // The Tamer goes to the hand and the purple Digimon to the trash straight from the
            // batch; the rest returns to the deck bottom.
            let mut ops = Vec::new();
            if !tamer.is_empty() {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: tamer,
                });
            }
            if !purple.is_empty() {
                ops.push(Op::TrashSelectedRevealed {
                    batch: batch.clone(),
                    offsets: purple,
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-072",
    name: "ピコデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Tamer card among them to your hand, and trash 1 purple Digimon card among them. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中のテイマーカード1枚を手札に加え、紫のデジモンカード1枚を破棄する。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張馴獸師卡加入手牌，並廢除1張紫色的數碼寶貝卡。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中的1张驯兽师卡牌加入手牌，丢弃1张紫色的数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PDIGI: CardDef = CardDef {
        number: "T-PDG",
        name: "PurpleDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUEDIGI: CardDef = CardDef {
        number: "T-BDG",
        name: "BlueDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [On Play]: reveal 3 = Tamer + purple Digimon + blue Digimon; add the Tamer to hand, trash the
    // purple Digimon, the blue Digimon (the remainder) goes to the deck bottom.
    #[test]
    fn on_play_adds_tamer_trashes_purple_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &TAMER, &PDIGI, &BLUEDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT8-072".into()];
        // deck (tail = top): Tamer (offset 0), purple Digimon (offset 1), blue Digimon (offset 2).
        g.players[0].deck = vec!["T-BDG".into(), "T-PDG".into(), "T-TAM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    // pick the Tamer offset (0) and the purple Digimon offset (1).
                    let t = options.iter().position(|c| c == "T-TAM").unwrap();
                    let p = options.iter().position(|c| c == "T-PDG").unwrap();
                    e.answer_choice(Answer::RoleIndices(vec![vec![t], vec![p]]))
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
            c.players[0].hand.iter().any(|x| x == "T-TAM"),
            "Tamer added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PDG"),
            "purple Digimon NOT in hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PDG"),
            "purple Digimon trashed"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-BDG"),
            "blue Digimon to deck bottom"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-BDG"),
            "blue Digimon NOT trashed"
        );
    }

    // Q1758: a non-purple Digimon is NOT a trash candidate (only the Tamer group is fillable here).
    #[test]
    fn non_purple_digimon_not_trashable() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BLUEDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT8-072".into()];
        // reveal: Tamer + blue Digimon + blue Digimon — the purple-Digimon group is EMPTY.
        g.players[0].deck = vec!["T-BDG".into(), "T-BDG".into(), "T-TAM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                    // The purple-Digimon group has no eligible options.
                    let pg = roles
                        .iter()
                        .flat_map(|r| &r.groups)
                        .find(|g| g.label == GroupLabel::Text(GROUP_PURPLE_DIGIMON.text().clone()))
                        .unwrap();
                    assert!(pg.eligible.is_empty(), "no purple Digimon to trash (Q1758)");
                    let t = options.iter().position(|c| c == "T-TAM").unwrap();
                    e.answer_choice(Answer::RoleIndices(vec![vec![t], vec![]]))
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
            c.players[0].hand.iter().any(|x| x == "T-TAM"),
            "Tamer added"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-BDG"),
            "blue Digimon never trashed"
        );
        // both blue Digimon went to the deck bottom (the remainder).
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-BDG").count(),
            2
        );
    }

    // No Tamer and no purple Digimon revealed → nothing added/trashed, all 3 to the deck bottom.
    #[test]
    fn nothing_eligible_all_to_bottom() {
        let reg = Registry::new(vec![&CARD, &BLUEDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT8-072".into()];
        g.players[0].deck = vec!["T-BDG".into(), "T-BDG".into(), "T-BDG".into()];
        let mut e = Engine::new(g, &reg);
        // All groups empty → `pick_grouped` auto-resolves to nothing (no prompt).
        let r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-BDG").count(),
            3,
            "all 3 to bottom"
        );
    }

    // Sanity: an unrelated field card so `inst` is exercised (DemiDevimon as a played Digimon).
    #[test]
    fn played_demidevimon_is_a_field_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, "BT8-072"));
        let e = Engine::new(g, &reg);
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    }
}
