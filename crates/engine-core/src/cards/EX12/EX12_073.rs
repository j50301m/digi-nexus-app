//! EX12-073 Giant Meat（巨大肉） — Option / White / play cost 3 / [NSp]/[DS]/[NSo]/[WG]/[ME]/[VB].
//! [Effect]
//!   ＜Use Req. ([NSp]/[DS]/[NSo]/[WG]/[ME]/[VB] trait)＞ (Specified cards let you ignore color
//!     requirements.)
//!   [Main] Reveal the top 3 cards of your deck. Add 1 [NSp], [DS], [NSo], [WG], [ME] or [VB]
//!     trait card among them to the hand. Return the rest to the bottom of the deck. Then, place
//!     this card in the battle area.
//!   [Main] ＜Delay＞
//!     ・Gain 2 memory.
//! [Inherited] (none)
//! [Security] [Security] Place this card in the battle area.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_073::GROUP_USE_REQ_TRAIT;

use crate::decision::prompt::catalog::ex12_073::REVEAL_ADD;

/// A card with any of the six ＜Use Req.＞ traits — the reveal-add filter AND the colour waiver.
fn any_of_six_traits(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_073::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_073::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex12_073::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::ex12_073::TRAIT_EXACT_4.matches(&d)
        || crate::card_query::catalog::ex12_073::TRAIT_EXACT_5.matches(&d)
        || crate::card_query::catalog::ex12_073::TRAIT_EXACT_6.matches(&d)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    any_of_six_traits(card)
}

/// On-use `[Main]`: reveal top 3, add 1 matching card, rest to bottom, then place this in battle.
fn main_reveal_then_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let mut ops: Vec<Op> = Vec::new();
            if !reveal.is_empty() {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, any_of_six_traits);
                let n = eligible.len().min(1) as u8; // forced "add 1", up to availability
                let to_hand_offsets = if n == 0 {
                    Vec::new()
                } else {
                    ctx.pick_grouped_from_revealed_prompt(
                        &reveal,
                        vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_USE_REQ_TRAIT.clone()),
                            eligible,
                            min: n,
                            max: n,
                        }],
                        &REVEAL_ADD,
                    )?
                };
                ops.push(Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                });
            }
            // "Then, place this card in the battle area." (unconditional — even with an empty deck).
            ops.push(Op::PlaceThisOptionInBattle);
            Ok(Outcome::Sequence(ops))
        },
    ))
}

use crate::decision::prompt::catalog::ex12_073::DELAY_GATE;

/// In-battle ＜Delay＞ payload: trash this Option (the activation cost), then gain 2 memory.
const DELAY_GAIN_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the
        // run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

fn security_place_in_battle(_: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-073",
    name: "巨大肉",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[
        crate::TypeTrait::NSP,
        crate::TypeTrait::DS,
        crate::TypeTrait::NSO,
        crate::TypeTrait::WG,
        crate::TypeTrait::ME,
        crate::TypeTrait::VB,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 [NSp], [DS], [NSo], [WG], [ME] or [VB] trait card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴「NSp」/「DS」/「NSo」/「WG」/「ME」/「VB」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「NSp」/「DS」/「NSo」/「WG」/「ME」/「VB」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“NSp”/“DS”/“NSo”/“WG”/“ME”/“VB”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞・Gain 2 memory.",
                "【メイン】≪ディレイ≫・メモリー+2。",
                "【主要】《延遲》・記憶體+2。",
                "【主要】《延迟》\n·内存值+2。",
            ),
        },
    ],
    effects: &[
        // On-use [Main] (Hand): reveal-add + place in battle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_then_place(ctx),
        }),
        // In-battle ＜Delay＞ [Main] (Top): trash this + gain 2 memory.
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_GAIN_MEMORY_STAGES,
            },
        ),
        // [Security]: place this card in the battle area.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_place_in_battle(ctx),
            },
        ),
    ],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A RED [ME]-trait Digimon: the ＜Use Req.＞ waiver source (no white card anywhere) and a
    // matching reveal target.
    static ME_RED: CardDef = CardDef {
        number: "T-MERED",
        name: "Meredmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    // No matching trait — goes to the deck bottom.
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] via the ＜Use Req.＞ waiver (no white card in play): reveal 3, add the [ME] card,
    // rest to bottom, the Option lands in the battle area.
    #[test]
    fn use_via_waiver_reveals_adds_and_places() {
        let reg = Registry::new(vec![&CARD, &ME_RED, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-MERED"])); // the red [ME] waiver source
        g.players[0].hand = vec!["EX12-073".into()];
        // Deck top→down: ME_RED (offset 0, matching), then two vanillas.
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into(), "T-MERED".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MERED"),
            "the matching [ME] card was added to the hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the 2 non-matching cards went to the bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-073")),
            "the Option was placed in the battle area (＜Use Req.＞ waived the colour)"
        );
        assert_eq!(crate::memory_from(c, 0), 5 - 3, "paid the use cost 3");
    }

    // ＜Delay＞ on a later turn: trash the placed Option, gain 2 memory.
    #[test]
    fn delay_trashes_and_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &ME_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["EX12-073"]).with_effect_placement()); // placed on a prior turn
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed (＜Delay＞ activation cost)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX12-073"),
            "the Option landed in the trash"
        );
        assert_eq!(crate::memory_from(c, 0), 3 + 2, "gained 2 memory");
    }

    // [Security]: place this card in the battle area (no reveal on this route).
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &VANILLA]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-VAN"])); // the p1 attacker
        g.players[0].security = vec!["EX12-073".into()];
        g.players[0].deck = vec!["T-VAN".into(); 3]; // untouched — proves no reveal happened
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-073")),
            "the Option was placed in the battle area from security"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "the security route does NOT reveal"
        );
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &ME_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["EX12-073"]).with_effect_placement()); // placed on a prior turn
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "EX12-073"));
        assert_eq!(crate::memory_from(c, 0), 3, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
