//! BT8-060 Ryudamon（リュウダモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beast]/[X-Antibody],
//! Vaccine.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [X-Antibody] in its traits
//!         and 1 [Yuji Musya] among them to your hand. Place the remaining cards at the bottom of
//!         your deck in any order.
//! Inherited: [All Turns] While this Digimon has [X-Antibody] in its traits, it gains ＜Decoy (Black)＞.
//!            (When one of your other black Digimon would be deleted by an opponent's effect, you may
//!            delete this Digimon to prevent that deletion.)
//! Security: (none)

use crate::card_query::catalog::bt8_060 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt8_060::GROUP_X_ANTIBODY_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt8_060::GROUP_YUJI_MUSYA;

use crate::decision::prompt::catalog::bt8_060::REVEAL_PROMPT;

fn x_antibody_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt8_060::TRAIT_EXACT_1.matches(&d)
}
fn yuji_musya(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_X_ANTIBODY_TRAIT.clone()),
                    eligible: eligible_where(&x_antibody_trait),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_YUJI_MUSYA.clone()),
                    eligible: eligible_where(&yuji_musya),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-060",
    name: "リュウダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [X-Antibody] in its traits and 1 [Yuji Musya] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つカードと「武者ユージ」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「X抗體」特徵的卡片和「武者勇治」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“X抗体”特征的卡牌和1张“武者勇治”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| crate::card_query::catalog::bt8_060::TRAIT_EXACT_1.matches(&d))
            },
            grants: &[Modifier::Keyword(Property::Decoy {
                colors: &[Color::Black],
                traits: &[],
            })],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XCARD: CardDef = CardDef {
        number: "T-XCARD",
        name: "Xmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static YUJI: CardDef = CardDef {
        number: "T-YUJI",
        name: "武者ユージ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A plain black Digimon to be the OTHER black Digimon protected by ＜Decoy (Black)＞.
    static BLACK_ALLY: CardDef = CardDef {
        number: "T-BALLY",
        name: "Blackally",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A colourless opponent [Main] that deletes 1 of your opponent's Digimon (to trigger the Decoy).
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g
    }

    // [On Play]: top 3 = [X-Antibody card, Yuji Musya, Filler] → add the X card AND Yuji Musya; the
    // filler returns to the deck bottom.
    #[test]
    fn on_play_adds_x_antibody_and_yuji() {
        let reg = Registry::new(vec![&CARD, &XCARD, &YUJI, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-060".into()];
        // top3 = XCARD(o0), YUJI(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-YUJI".into(), "T-XCARD".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseGrouped { groups, .. }) => {
                assert_eq!(groups[0].eligible, vec![0], "[X-Antibody] group");
                assert_eq!(groups[1].eligible, vec![1], "[Yuji Musya] group");
            }
            other => panic!("expected ChooseGrouped, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XCARD".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YUJI".to_string())
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the filler went to the deck bottom"
        );
    }

    // Inherited ＜Decoy (Black)＞: the box is `ActiveAt::Inherited`, so Ryudamon must be a
    // digivolution card UNDER a carrier whose CURRENT top has [X-Antibody] ("this Digimon" = the
    // carrier, §4-3-3). That carrier becomes the Decoy — the opponent's effect deleting ANOTHER of
    // your black Digimon can be prevented by deleting the carrier. (A naked Ryudamon on top scans as
    // `ActiveAt::Top`, so its inherited box is dormant — it can't be the Decoy itself.)
    #[test]
    fn inherited_decoy_black_protects_other_black_digimon() {
        let reg = Registry::new(vec![&CARD, &XCARD, &BLACK_ALLY, &KILL]);
        let mut g = base_game();
        g.turn = 1; // opponent's (p1's) turn — p1's effect does the deleting
        g.memory = -3;
        // An [X-Antibody] black carrier over Ryudamon = the Decoy (iid 1).
        g.players[0].battle.push(inst(1, &["BT8-060", "T-XCARD"]));
        g.players[0].battle.push(inst(2, &["T-BALLY"])); // another black Digimon (the protected one)
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        // p1 targets the black ally (iid 2) for deletion.
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        // The ＜Decoy (Black)＞ raises a `ChooseDigimon` over the protectors (iid 1) — picking it
        // pays the Decoy cost (deletes the carrier) to save iid 2.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // pay the Decoy: delete the carrier
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the black ally survives (Decoy paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted as the Decoy cost"
        );
    }

    // Without [X-Antibody] on the carrier's top, the inherited ＜Decoy＞ grant is inactive — the
    // opponent's deletion of the black ally goes through (no Decoy offered).
    #[test]
    fn no_decoy_when_top_lacks_x_antibody() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BLACK_ALLY, &KILL]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn
        g.memory = -3;
        // A non-X top over Ryudamon → the carrier's current traits lack [X-Antibody] → no ＜Decoy＞.
        g.players[0].battle.push(inst(1, &["BT8-060", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-BALLY"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2])); // target the black ally
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "no ＜Decoy＞ (carrier top lacks [X-Antibody]) → the black ally is deleted"
        );
    }
}
