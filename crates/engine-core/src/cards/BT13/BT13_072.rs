//! BT13-072 DoruGreymon（ドルグレモン） — Digimon / Black / Lv.5 / DP 8000 / play 8 / digivolve Black 3 from Lv.4
//! Traits: Beast Dragon · X-Antibody · Form Ultimate · Attribute Data
//! [Effect] [When Digivolving] Reveal the top 3 cards of your deck. Place 1 card with the [X Antibody]
//!   trait among them as this Digimon's bottom digivolution card. If a card was placed by this effect,
//!   this Digimon's DP can't be reduced until the end of your opponent's turn. Trash the rest.
//! [Inherited] [End of Your Turn][Once Per Turn] You may place 1 Digimon card with the [X Antibody]
//!   trait from your hand as this Digimon's bottom digivolution card.
//! [Security] (none)
//!
//! - inherited `[End of Your Turn][OPT]`: optionally place 1 [X-Antibody]-trait Digimon from HAND as
//!   the BOTTOM digivolution card (labeled yes/no gate then a mandatory pick; skipped when none).

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_072::GROUP_X_ANTIBODY_TRAIT;

use crate::decision::prompt::catalog::bt13_072::HAND_GATE;
use crate::decision::prompt::catalog::bt13_072::HAND_PICK;
use crate::decision::prompt::catalog::bt13_072::PLACE_PICK;

/// A card with the [X-Antibody] trait (§A7 rule-trait view).
fn x_antibody_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt13_072::TRAIT_EXACT_1.matches(&d)
}
/// An [X-Antibody]-trait DIGIMON (the inherited place is a "Digimon card").
fn x_antibody_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && x_antibody_trait(d)
}

fn when_digivolving_reveal_place(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible = revealed_offsets_where(&reveal, x_antibody_trait);
            let chosen = if eligible.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_X_ANTIBODY_TRAIT.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                    &PLACE_PICK,
                )?
            };
            if chosen.is_empty() {
                return Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]));
            }
            Ok(Outcome::then_sequence(
                vec![Op::PlaceRevealedUnder {
                    batch: batch.clone(),
                    offsets: chosen,
                    host: me.clone(),
                    below_top: false,
                }],
                move |ctx, applied| {
                    let mut ops = Vec::new();
                    if applied.count(0) > 0 {
                        ops.push(Op::GrantImmunity {
                            targets: vec![me],
                            immunity: Immunity::DpReduction,
                            duration: until_their_turn_end(ctx),
                        });
                    }
                    ops.push(Op::TrashRevealed { batch });
                    Ok(Outcome::Sequence(ops))
                },
            ))
        },
    ))
}

fn inherited_end_of_turn_place(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 [X Antibody]-trait Digimon card from your HAND" (hand-only, contrast the helper's combined
    // hand + under-Tamer source).
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| x_antibody_digimon(&d)))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&HAND_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&sel) = ctx.pick_from_cards_prompt(opts, 1, 1, &HAND_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(sel) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardUnderAsDigivolution {
                host: me,
                hand_index,
                bottom: true,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-072",
    name: "ドルグレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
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
                "[When Digivolving] Reveal the top 3 cards of your deck. Place 1 card with the [X Antibody] trait among them as this Digimon's bottom digivolution card. If a card was placed by this effect, this Digimon's DP can't be reduced until the end of your opponent's turn. Trash the rest.",
                "【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つカード1枚をこのデジモンの進化元の下に置く。この効果で置いたなら、次の相手のターン終了まで、このデジモンはDPをマイナスされない。残りは破棄する。",
                "【進化時】從我方卡組最上面翻開3張卡片。將其中1張擁有「X抗體」特徵的卡片放置在此數碼寶貝的進化元下面。若以此效果放置卡片，在下一個對方回合結束前，此數碼寶貝不會減少DP值。廢除其餘卡片。",
                "【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“X抗体”特征的卡牌置于此数码宝贝的进化源最下方。若通过此效果放置了卡牌，则直到下个对方的回合结束为止，此数码宝贝的DP不会被减少。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] You may place 1 Digimon card with the [X Antibody] trait from your hand as this Digimon's bottom digivolution card.",
                "【自分のターン終了時】[ターンに1回]自分の手札から、特徴に「X抗体」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。",
                "【我方回合結束時】［每回合1次］從我方手牌中，可將1張擁有「X抗體」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。",
                "【我方的回合结束时】[每回合1次]可以从我方的手牌中，将1张拥有“X抗体”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。",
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
                run: |ctx| when_digivolving_reveal_place(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_turn_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "ドルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static XCARD: CardDef = CardDef {
        number: "T-X",
        name: "デクスドルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: reveal X-Antibody + 2 fillers → place the X-card under (bottom), trash rest,
    // grant DpReduction immunity.
    #[test]
    fn when_digivolving_places_x_antibody_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC4, &XCARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"])); // Lv.4 source
        g.players[0].hand = vec!["BT13-072".into()];
        // The §8-1-3 digivolve draw (in `do_digivolve_stack`) fires BEFORE [When Digivolving], so it
        // consumes the very top first. Put a FILL on top as draw fodder; the post-draw top 3 then
        // reveal T-X(o0), FILL(o1), FILL(o2) so an [X Antibody] card is among them.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-X".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![off]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(event,
            ClientEvent::Moved { to: Zone::Trash, cards, .. }
                if cards.iter().flatten().any(|card| card == "T-X"))),
            "the selected X card goes directly under the host, never through trash"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-X"),
            "X-Antibody placed at the bottom"
        );
        assert!(
            me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::DpReduction))),
            "DpReduction immunity granted (a card was placed)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest was trashed"
        );
    }

    // [When Digivolving] with no X-Antibody revealed: trash all 3, NO immunity.
    #[test]
    fn when_digivolving_no_x_antibody_no_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT13-072".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            !me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::DpReduction))),
            "no immunity (no [X Antibody] card placed)"
        );
    }

    // Inherited [End of Your Turn][OPT]: place an [X Antibody] Digimon from hand under the carrier.
    #[test]
    fn inherited_end_of_turn_places_from_hand() {
        let reg = Registry::new(vec![&CARD, &XCARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0; // your turn ending
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // DoruGreymon buried under a carrier → its inherited box is live for p0.
        g.players[0].battle.push(inst(1, &["BT13-072", "T-CAR"]));
        g.players[0].hand = vec!["T-X".into()];
        let mut e = Engine::new(g, &reg);
        // End p0's turn → the [End of Your Turn] box fires.
        let mut r = e.act(Action::Pass);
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-X"),
            "placed at the bottom from hand"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the X-Antibody card left the hand"
        );
    }
}
