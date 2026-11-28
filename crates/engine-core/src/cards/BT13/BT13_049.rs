//! BT13-049 Lalamon（ララモン） — Green Digimon / Lv.3 / DP 1000 / play 3 / digivolve: Green Lv.2 cost 0.
//! Traits: Vegetation · Form Rookie · Attribute Data.
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Vegetation],
//!   [Plant], or [Fairy] in one of its traits and 1 [Yoshino Fujieda] among them to the hand. Place
//!   the rest at the bottom of the deck in any order.
//! [Inherited] [Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green
//!   Tamer, reduce the digivolution cost by 1.
//! [Security] (none)
//! Q&A: none. Reveal-add idiom (BT12-034): two distinct sequential single-group picks (the trait
//!   Digimon and the [Yoshino Fujieda]); each clause is mandatory-when-available, rest to deck bottom.

use crate::card_query::catalog::bt13_049 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_049::GROUP_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_049::GROUP_YOSHINO;

use crate::decision::prompt::catalog::bt13_049::ADD_TRAIT_PROMPT;
use crate::decision::prompt::catalog::bt13_049::ADD_YOSHINO_PROMPT;

/// 「特徴に「植物型」か「妖精型」を含むデジモンカード」.
fn trait_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (d.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
            || d.matches_trait(&query::TRAIT_CONTAINS_FAIRY))
}
fn yoshino(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_3)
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
            // ONE window: "add 1 trait Digimon and 1 [Yoshino Fujieda]" (each mandatory when a
            // candidate exists) — "two distinct cards" is the window's unconditional cross-role exclusion.
            let trait_offsets = offsets_where(&trait_digimon);
            let yoshino_offsets = offsets_where(&yoshino);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_TRAIT_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TRAIT.clone()),
                            eligible: trait_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_YOSHINO_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YOSHINO.clone()),
                            eligible: yoshino_offsets,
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

/// Inherited `[Your Turn][Once Per Turn]` `When::WouldDigivolve` cost reducer: while a green Tamer is
/// in play, a digivolve of the carrier costs 1 less. Authored as a `Replace::ReduceDigivolveCost`
/// reducer (an inherited under-card reduction can't be a declarative `digivolve_cost_mods` entry —
/// that path reads only the source's TOP card; the BT11-061 idiom).
fn inherited_would_digivolve_reduce(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing); // only the carrier this box sits under
    }
    // "if you have a green Tamer" — a Tamer whose effective colours include green.
    let has_green_tamer = ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
            && ctx
                .game
                .effective_colors(ctx.registry, &i.iid())
                .contains(&Color::Green)
    });
    if !has_green_tamer {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-049",
    name: "ララモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Vegetation], [Plant], or [Fairy] in one of its traits and 1 [Yoshino Fujieda] among them to the hand. Place the rest at the bottom of the deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「植物型」か「妖精型」を含むデジモンカードと「藤枝淑乃」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中含有「植物型」或「妖精型」特徵的數碼寶貝卡和「藤枝淑乃」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“植物型”或“妖精型”的数码宝贝卡牌和1张“藤枝淑乃”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが進化するとき、緑の自分のテイマーがいるなら、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化時，若場上存在我方綠色馴獸師，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化时，若我方的场上存在绿色驯兽师，则需支付的费用-1。",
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
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_digivolve_reduce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FAIRY_DGM: CardDef = CardDef {
        number: "T-FAIRY",
        name: "Fairymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    static YOSHINO: CardDef = CardDef {
        number: "T-YOSH",
        name: "藤枝淑乃",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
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
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 green target with Lalamon under it (so the inherited reducer is live).
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 = Fairy Digimon + Yoshino + filler → add both, rest to deck bottom.
    #[test]
    fn on_play_adds_trait_digimon_and_yoshino() {
        let reg = Registry::new(vec![&CARD, &FAIRY_DGM, &YOSHINO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-049".into()];
        // tail = top: Fairy (o0), Yoshino (o1), filler.
        g.players[0].deck = vec!["T-FILL".into(), "T-YOSH".into(), "T-FAIRY".into()];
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
                .any(|card| card.number() == &"T-FAIRY".to_string()),
            "trait Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YOSH".to_string()),
            "Yoshino added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the rest to deck bottom"
        );
    }

    // Inherited [Your Turn]: with a green Tamer in play, digivolving a Lalamon-carrying source costs
    // 1 less (Green4 line cost 4 → 3).
    #[test]
    fn inherited_reduces_digivolve_with_green_tamer() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &GREEN4, &YOSHINO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // A Lv.3 green source with Lalamon as a digivolution card under it (inherited box live).
        g.players[0].battle.push(inst(1, &["BT13-049", "T-G3"]));
        g.players[0].battle.push(inst(2, &["T-YOSH"])); // a green Tamer
        g.players[0].hand = vec!["T-G4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            7,
            "Green4 line cost 4 − 1 = 3 (10 → 7)"
        );
    }

    // No green Tamer → no reduction (cost 4, 10 → 6).
    #[test]
    fn inherited_no_reduce_without_green_tamer() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-049", "T-G3"]));
        g.players[0].hand = vec!["T-G4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            6,
            "no green Tamer → full cost 4 (10 → 6)"
        );
    }
}
