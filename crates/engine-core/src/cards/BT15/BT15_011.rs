//! BT15-011 Tyrannomon（ティラノモン） — Digimon / Red,Purple / Lv.4 / DP 4000 / play 4 / digivolve Red,Purple 3
//!   from Lv.3 / Champion / Data / [Dinosaur]/[SoC].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[SoC] trait: Cost 2
//!         ＜Blocker＞
//!         [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with the [SoC] trait and
//!           1 such Tamer card among them to the hand. Return the rest to the bottom of the deck. If
//!           you added cards, trash 1 card in your hand.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2494 — if only one of the two types ([SoC] Digimon / [SoC] Tamer) is revealed, you may still
//!   add that one. Q2495 — a Tamer WITHOUT the [SoC] trait can't be added. Q2496 — if cards that are
//!   targets of this effect are revealed, you MUST add as many as possible (the adds are mandatory,
//!   not "you may").
//!
//! - digivolve: the printed Red,Purple cost-3 line is a 2-COLOUR requirement = TWO single-colour OR
//!   lines (Red Lv.3 cost 3 / Purple Lv.3 cost 3). PLUS the [Special Digivolution Condition] line:
//!   any Lv.3 with the [SoC] trait, cost 2 (colour-agnostic).
//!
//! - `[On Play]`: reveal top 4; add 1 [SoC] Digimon card AND 1 [SoC] Tamer card (each MANDATORY when
//!   revealed, Q2496; the two are DISTINCT card types so they never overlap). The rest to the deck
//!   bottom after actual owned additions. "If you added cards, trash 1 card in your hand" — a mandatory
//!   trash of 1 hand card when ≥1 was really added. The mandatory trash reads the actual hand after
//!   the rest returns; no predicted hand index is needed.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_011::GROUP_SOC_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_011::GROUP_SOC_TAMER;

use crate::decision::prompt::catalog::bt15_011::ADD_SOC_DIGIMON;
use crate::decision::prompt::catalog::bt15_011::ADD_SOC_TAMER;
use crate::decision::prompt::catalog::bt15_011::TRASH_PICK;

fn has_soc(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt15_011::TRAIT_EXACT_1.matches(&d)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        add_revealed,
    ))
}

fn add_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // ONE window: the [SoC] Digimon add (mandatory when revealed, Q2496) and the [SoC]
    // Tamer add (Q2495) are roles over the same reveal. The roles' card types are disjoint, so the
    // window's unconditional cross-role exclusion never bites here.
    let digimon_offsets: Vec<DeckOffset> =
        revealed_offsets_where(&reveal, |d| d.is_digimon_card() && has_soc(d));
    let tamer_offsets: Vec<DeckOffset> =
        revealed_offsets_where(&reveal, |d| d.card_type() == CardType::Tamer && has_soc(d));
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: ADD_SOC_DIGIMON.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_SOC_DIGIMON.clone()),
                    eligible: digimon_offsets,
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: ADD_SOC_TAMER.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_SOC_TAMER.clone()),
                    eligible: tamer_offsets,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
    if to_hand_offsets.is_empty() {
        return return_then_trash(batch, false);
    }
    Ok(Outcome::then_sequence(
        vec![Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: to_hand_offsets,
        }],
        move |_, applied| return_then_trash(batch, applied.count(0) > 0),
    ))
}

fn return_then_trash(batch: RevealBatch, added: bool) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: Vec::new(),
        }],
        move |ctx, _| {
            if !added {
                return Ok(Outcome::Nothing);
            }
            let hand = ctx.game.own_hand().to_vec();
            let indices = ctx.pick_from_cards_prompt(hand, 1, 1, &TRASH_PICK)?;
            Ok(if indices.is_empty() {
                Outcome::Nothing
            } else {
                Outcome::Sequence(vec![Op::TrashFromHand {
                    player: ctx.controller,
                    indices,
                }])
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-011",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[SoC] trait: Cost 2 (colour-agnostic).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["SoC"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::SOC],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with the [SoC] trait and 1 such Tamer card among them to the hand. Return the rest to the bottom of the deck. If you added cards, trash 1 card in your hand.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「SoC」を持つデジモンカードとテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。加えたなら、自分の手札を1枚破棄する。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中擁有「SoC」特徵的數碼寶貝卡和馴獸師卡各1張加入手牌。其餘卡片放回卡組下面。若有加入手牌，廢除我方手牌1張。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“SoC”特征的数码宝贝卡牌和1张拥有“SoC”特征的驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。若加入了手牌，则丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOC_DIGIMON: CardDef = CardDef {
        number: "T-SD",
        name: "SocDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static SOC_TAMER: CardDef = CardDef {
        number: "T-ST",
        name: "SocTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "PlainTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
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
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOC3: CardDef = CardDef {
        number: "T-SOC3",
        name: "SocEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 4 = SoC Digimon, SoC Tamer, filler, filler → add both, then trash 1 hand card.
    #[test]
    fn on_play_adds_soc_digimon_and_tamer_then_trashes() {
        let reg = Registry::new(vec![&CARD, &SOC_DIGIMON, &SOC_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-011".into(), "T-FILL".into()]; // a spare to trash
        // top 4 (tail = top): SOC_DIGIMON(o0), SOC_TAMER(o1), FILLER(o2), FILLER(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-ST".into(),
            "T-SD".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    resume_with_reveal_order(&mut e, greedy_role_answer(&roles))
                }
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0]
                            .hand
                            .iter()
                            .any(|c| c == SOC_DIGIMON.number)
                    );
                    assert!(
                        e.game().players[0]
                            .hand
                            .iter()
                            .any(|c| c == SOC_TAMER.number)
                    );
                    assert_eq!(
                        e.game().players[0].deck.len(),
                        2,
                        "rest returned before the hand-trash question"
                    );
                    let mut restored = Engine::restore(e.snapshot(), &reg);
                    let just_added = restored.game().players[0]
                        .hand
                        .iter()
                        .position(|c| c == SOC_DIGIMON.number)
                        .unwrap();
                    assert_eq!(
                        resume_with_reveal_order(&mut restored, Answer::Indices(vec![just_added])),
                        StepResult::Idle
                    );
                    assert!(
                        restored.committed().players[0]
                            .trash
                            .iter()
                            .any(|c| c == SOC_DIGIMON.number)
                    );
                    assert!(
                        restored.committed().players[0]
                            .hand
                            .iter()
                            .any(|c| c == SOC_TAMER.number)
                    );
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0])) // original branch still trashes the spare filler
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SD"),
            "SoC Digimon added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ST"),
            "SoC Tamer added"
        );
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "trashed exactly 1 hand card after adding"
        );
    }

    // Q2495: a Tamer WITHOUT the [SoC] trait can't be added — only the SoC Digimon is added.
    #[test]
    fn plain_tamer_not_added() {
        let reg = Registry::new(vec![&CARD, &SOC_DIGIMON, &PLAIN_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-011".into(), "T-FILL".into()]; // a spare to trash, so T-SD survives
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-PT".into(),
            "T-SD".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut tamer_pick_seen = false;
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
            let d = e.decision().expect("d");
            // The merged window always shows both roles; "a Tamer add was offered" now means the
            // tamer ROLE has an eligible candidate.
            if let DecisionKind::ChooseRevealedRoles { roles, .. } = &d.kind
                && roles.iter().any(|role| {
                    role.label == ADD_SOC_TAMER.text().clone()
                        && role.groups.iter().any(|g| !g.eligible.is_empty())
                })
            {
                tamer_pick_seen = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the spare filler
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !tamer_pick_seen,
            "no [SoC] Tamer revealed → no Tamer add prompt (Q2495)"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SD"),
            "SoC Digimon still added"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PT"),
            "the non-[SoC] Tamer was not added"
        );
    }

    // [Special Digivolution Condition]: a Lv.3 [SoC] source digivolves via the cost-2 line.
    #[test]
    fn special_soc_digivolve_line() {
        let reg = Registry::new(vec![&CARD, &SOC3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SOC3"])); // a Lv.3 [SoC] (purple) source
        g.players[0].hand = vec!["BT15-011".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4]; // §8-1-3 draw + no SoC reveals
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT15-011"),
            "digivolved onto the Lv.3 [SoC] source"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 2,
            "paid the [SoC] special line cost 2"
        );
    }
}
