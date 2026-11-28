//! BT13-048 Salamon（プロットモン） — Green Digimon / Lv.3 / DP 1000 / play 3 / digivolve Green Lv.2 cost 0.
//! Traits: Mammal · Form Rookie · Attribute Vaccine.
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Beast], [Animal],
//!   or [Sovereign], other than [Sea Animal], in one of its traits and 1 Digimon card with the
//!   [Royal Knight] trait among them to the hand. Place the rest at the bottom of the deck in any
//!   order.
//! [Inherited] [Your Turn] While this Digimon has [Beast], [Animal], or [Sovereign], other than
//!   [Sea Animal], in one of its traits or the [Royal Knight] trait, it gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt13_048 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_048::GROUP_BEAST_ANIMAL_SOVEREIGN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_048::GROUP_ROYAL_KNIGHT;

use crate::decision::prompt::catalog::bt13_048::ADD_BEAST_PROMPT;
use crate::decision::prompt::catalog::bt13_048::ADD_RK_PROMPT;

/// 「特徴に「獣」を含む」デジモンカード — Q3377: the fragment covers 獣型/獣人型/海獣型/聖獣型…
fn beast_fragment_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && d.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN)
}
/// A Digimon with the [Royal Knight] trait.
fn royal_knight_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::bt13_048::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let beast_offsets = offsets_where(&beast_fragment_digimon);
            let rk_offsets = offsets_where(&royal_knight_digimon);
            // ONE window: both adds are roles over the same reveal — "two distinct cards" is
            // the window's unconditional cross-role exclusion.
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_BEAST_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_BEAST_ANIMAL_SOVEREIGN.clone()),
                            eligible: beast_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_RK_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ROYAL_KNIGHT.clone()),
                            eligible: rk_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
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

/// Inherited `[Your Turn]`: +2000 while the carrier's top is 「特徴に「獣」を含むか特徴に
/// 「ロイヤルナイツ」を持つ」.
fn plus_2000_if_traits_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN)
            || crate::card_query::catalog::bt13_048::TRAIT_EXACT_1.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT13-048",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Beast], [Animal], or [Sovereign], other than [Sea Animal], in one of its traits and 1 Digimon card with the [Royal Knight] trait among them to the hand. Place the rest at the bottom of the deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「獣」を含むデジモンカードと特徴に「ロイヤルナイツ」を持つデジモンカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中含有「獸」特徵的數碼寶貝卡和擁有「皇家騎士」特徵的數碼寶貝卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“兽”的数码宝贝卡牌和1张拥有“皇家骑士”特征的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: plus_2000_if_traits_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BEAST_D: CardDef = CardDef {
        number: "T-BEAST",
        name: "Beastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static RK_D: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static SEA: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC], // no trait contains the 「獣」 fragment
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // [On Play]: reveal 3 = Beast + RoyalKnight + filler → add both, rest to bottom.
    #[test]
    fn on_play_adds_beast_and_royal_knight() {
        let reg = Registry::new(vec![&CARD, &BEAST_D, &RK_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-048".into()];
        // tail = top: BEAST (o0), RK (o1), FILLER (o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-RK".into(), "T-BEAST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BEAST".to_string()),
            "Beast added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RK".to_string()),
            "Royal Knight added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "rest to deck bottom"
        );
    }

    // A Digimon whose traits contain no 「獣」 is not in the group.
    #[test]
    fn a_digimon_without_the_beast_fragment_is_excluded() {
        let reg = Registry::new(vec![&CARD, &SEA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-048".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-SEA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SEA".to_string()),
            "no 「獣」 in its traits ⇒ not addable"
        );
    }

    // Inherited [Your Turn]: a Beast carrier with Salamon buried → +2000 on your turn.
    #[test]
    fn inherited_plus2000_under_beast_carrier() {
        let reg = Registry::new(vec![&CARD, &BEAST_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-048", "T-BEAST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000, "5000 + 2000");
    }

    // Inherited inactive on the opponent's turn ([Your Turn]).
    #[test]
    fn inherited_inactive_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &BEAST_D]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-048", "T-BEAST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "no bonus on opp turn"
        );
    }
}
