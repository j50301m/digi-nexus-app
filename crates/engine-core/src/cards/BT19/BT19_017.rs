//! BT19-017 Sangomon（サンゴモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Data /
//!   [Mollusk] [LIBERATOR].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Aqua] or [Sea Animal] in
//!           any of its traits and 1 card with the [LIBERATOR] trait among them to the hand. Return
//!           the rest to the bottom of the deck.
//!         (Rule) Trait: Has [Aquatic] Type.
//! Inherited: [End of Attack] [Once Per Turn] Gain 1 memory.
//! Security: (none)
//! Q&A: Q3072 — add as many of the targeted cards as possible (both, if both are revealed).
//!      Q3073 — the (Rule) means the card is always treated as also having [Aquatic] type.

use crate::card_query::catalog::bt19_017 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_017::GROUP_AQUA_OR_SEA_ANIMAL;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_017::GROUP_LIBERATOR;

use crate::decision::prompt::catalog::bt19_017::ADD_AQUA;
use crate::decision::prompt::catalog::bt19_017::ADD_LIBERATOR;

/// 「特徴に「水棲」を含む」カード (§A7 rule-trait view) — the fragment also covers 水棲哺乳類型/
/// 水棲獣人型/古代水棲獣人型.
fn aqua_or_sea(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_CONTAINS_AQUA_SEA_ANIMAL)
}
/// A card with the [LIBERATOR] trait.
fn liberator(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_2)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // ONE window: the [Aqua]/[Sea Animal] add and the [LIBERATOR] add are roles over
            // the same reveal — "one physical card satisfies at most one add" is the window's
            // unconditional cross-role exclusion.
            let aqua_offsets = revealed_offsets_where(&revealed, aqua_or_sea);
            let lib_offsets = revealed_offsets_where(&revealed, liberator);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_AQUA.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_AQUA_OR_SEA_ANIMAL.clone()),
                            eligible: aqua_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_LIBERATOR.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LIBERATOR.clone()),
                            eligible: lib_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_eoa_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-017",
    name: "サンゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] Gain 1 memory.",
                "【アタック終了時】[ターンに1回]メモリー+1。",
                "【攻擊結束時】［每回合1次］記憶體+1。",
                "【攻击结束时】[每回合1次]内存值+1。",
            ),
        },
        EffectText {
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Aqua] or [Sea Animal] in any of its traits and 1 card with the [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「水棲」を含むカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張含有「水棲」特徵的卡片和1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“水栖”的卡牌和1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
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
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_eoa_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AQUA: CardDef = CardDef {
        number: "T-AQ",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static LIB: CardDef = CardDef {
        number: "T-LB",
        name: "Libmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FI",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 (Aqua, Liberator, Filler) → add both targets, return the filler to bottom.
    #[test]
    fn on_play_adds_aqua_and_liberator_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &AQUA, &LIB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-017".into()];
        // deck top-of-stack = Vec tail. Put 3 cards on top: offset0=AQUA, offset1=LIB, offset2=FILLER.
        g.players[0].deck = vec!["T-FI".into(), "T-LB".into(), "T-AQ".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                // ONE window: greedy takes each role's sole eligible in role order.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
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
            c.players[0].hand.iter().any(|x| x == "T-AQ"),
            "added the [Sea Animal] card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LB"),
            "added the [LIBERATOR] card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FI"),
            "the filler was not added"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FI"),
            "the rest returned to the deck"
        );
    }

    // (Rule) 水棲型 surfaces alongside the printed 軟体型/リベレイター types.
    #[test]
    fn has_aquatic_rule_trait() {
        let traits: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(traits.contains(&"軟体型"), "keeps the printed 軟体型 type");
        assert!(traits.contains(&"リベレイター"), "keeps リベレイター");
        assert!(traits.contains(&"水棲型"), "gains the (Rule) 水棲型 type");
    }

    // Inherited [End of Attack][OPT]: the attacker carrying Sangomon gains 1 memory.
    #[test]
    fn inherited_end_of_attack_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // A Champion attacker (top T-FOE, DP 4000) with Sangomon as a digivolution card. The attacker
        // must WIN the security battle and stay on the field, else §11-6 [End of Attack] never fires
        // (`end_of_attack` only triggers for a surviving attacker) — so security is the lower-DP T-FI.
        g.players[0].battle.push(inst(1, &["BT19-017", "T-FOE"]));
        g.players[1].security = vec!["T-FI".into()];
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
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().memory >= 1,
            "carrier gained 1 memory at end of attack"
        );
    }
}
