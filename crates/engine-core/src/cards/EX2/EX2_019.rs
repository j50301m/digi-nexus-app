//! EX2-019 Renamon（レナモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beastkin], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect:
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Kyubimon], [Taomon], or
//!             [Sakuyamon] in its name and 1 [Rika Nonaka] among them to your hand. Place the
//!             remaining cards at the bottom of your deck in any order.
//! Inherited: [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more,
//!            gain 1 memory.
//! Security: (none)
//! (ja) 【登場時】自分のデッキの上から4枚オープンする。その中の名称に「キュウビモン」か「タオモン」か
//!      「サクヤモン」を含むカード1枚と「牧野留姫」1枚ずつを手札に加える。残ったカードは好きな順番で
//!      デッキの下に戻す。
//!
//! References: Q3306, Q3307–Q3309, §8-1-3.

use crate::card_query::catalog::ex2_019 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_019::GROUP_NAMED_CARD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_019::GROUP_RIKA;

use crate::decision::prompt::catalog::ex2_019::REVEAL_NAMED_PROMPT;
use crate::decision::prompt::catalog::ex2_019::REVEAL_RIKA_PROMPT;

/// §2-3-1-3 "in its name" (contains, alias-aware) — any card named Kyubimon/Taomon/Sakuyamon.
fn named_evolution(d: &impl CardFacts) -> bool {
    [
        &crate::card_query::catalog::ex2_019::NAME_CONTAINS_1,
        &crate::card_query::catalog::ex2_019::NAME_CONTAINS_2,
        &crate::card_query::catalog::ex2_019::NAME_CONTAINS_3,
    ]
    .iter()
    .any(|n| d.matches_name(n))
}

fn is_rika(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = top of deck = last `Vec` element).
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Kyubimon]/[Taomon]/[Sakuyamon]-name add (forced when a candidate
            // exists) and the [Rika Nonaka] add are roles over the same reveal — "two distinct cards" is
            // the window's unconditional cross-role exclusion.
            let named_offsets = offsets_where(&named_evolution);
            let rika_offsets = offsets_where(&is_rika);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_NAMED_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_NAMED_CARD.clone()),
                            eligible: named_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_RIKA_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RIKA.clone()),
                            eligible: rika_offsets,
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

// Inherited [Your Turn][OPT]: when YOU use an Option card whose current use cost at declaration is ≥ 2, gain 1
// memory.
fn inherited_option_gain(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "you use"
    }
    // "cost of 2 or more" = the current use cost at declaration (Q3308/Q3309).
    if facts.use_cost().absent_or(|c| c < 2) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-019",
    name: "レナモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, gain 1 memory.",
                "【自分のターン】［ターンに1回］自分が使用コスト2以上のオプションカードを使用したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，内存值+1。",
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Kyubimon], [Taomon], or [Sakuyamon] in its name and 1 [Rika Nonaka] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「キュウビモン」か「タオモン」か「サクヤモン」を含むカード1枚と「牧野留姫」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「九尾狐獸」或「祭師獸」或「沙古牙獸」的卡片和「牧野留姬」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“九尾兽”或“道士兽”或“咲耶兽”的卡牌和1张“牧野留姬”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KYUBI: CardDef = CardDef {
        number: "T-KYU",
        name: "キュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow Option with an original use cost of 2 (the ≥2 trigger source).
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigoption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    // A yellow Option with an original use cost of 1 (does NOT trigger).
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Smalloption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play]: reveal 4 → add the Kyubimon-named card + the Rika Nonaka; the filler to deck bottom.
    #[test]
    fn on_play_adds_named_and_rika() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &RIKA, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX2-019".into()];
        // tail = top: revealed top 4 = KYUBI(o0), RIKA(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-RIKA".into(),
            "T-KYU".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the named role takes Kyubimon (option 0), the Rika role option 1.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-KYU".to_string()),
            "Kyubimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RIKA".to_string()),
            "Rika added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler to deck bottom"
        );
    }

    // [On Play] with a SHORT deck (< 4): reveal ONLY the cards present, add the named card, no panic.
    // (The `n: look as u8` value passed to Op::owned reveal routing is behaviorally equal to the old `n: 4`
    // because `reveal_pop` clamps to `min(n, deck.len())`; this test guards the short-deck offset /
    // add-1 path — that a deck < 4 resolves cleanly — not the cosmetic count value itself.)
    #[test]
    fn reveal_with_short_deck() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX2-019".into()];
        // Only 2 cards: tail = top → revealed = KYUBI(o0), FILL(o1). No Rika candidate.
        g.players[0].deck = vec!["T-FILL".into(), "T-KYU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                // ONE window: greedy takes Kyubimon for the named role; the Rika role is empty.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "resolved without panic on a short deck"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-KYU".to_string()),
            "Kyubimon added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler back to deck bottom"
        );
    }

    // Inherited [Your Turn][OPT]: buried under a Digimon, using a cost-2 Option gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPT2, &FILLER]);
        let mut g = base();
        // Renamon buried under a Kyubimon → its inherited box is live.
        let mut carrier = on_field(1, "EX2-019");
        *carrier.stack_mut() = vec!["EX2-019".into(), "T-KYU".into()];
        g.players[0].battle.push(carrier);
        g.players[0].hand = vec!["T-OPT2".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
            r = e.answer_choice(Answer::Bool(false));
        }
        // −2 (use the Option) +1 (inherited gain) = net −1.
        assert_eq!(
            e.committed().memory,
            before - 1,
            "cost-2 Option → +1 memory"
        );
    }

    // Inherited negative: a cost-1 Option does NOT trigger the gain.
    #[test]
    fn inherited_no_gain_on_cost1_option() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPT1, &FILLER]);
        let mut g = base();
        let mut carrier = on_field(1, "EX2-019");
        *carrier.stack_mut() = vec!["EX2-019".into(), "T-KYU".into()];
        g.players[0].battle.push(carrier);
        g.players[0].hand = vec!["T-OPT1".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            before - 1,
            "cost-1 Option → no memory gain (just −1 use)"
        );
    }
}
