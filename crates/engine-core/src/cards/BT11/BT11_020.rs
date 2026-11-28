//! BT11-020 Gaomon（ガオモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Beast].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Gaogamon] in its
//!         name and 1 blue Tamer card among them to your hand. Trash the rest.
//! Inherited: [When Attacking][Once Per Turn] If you have a Tamer in play, return 1 of your
//!         opponent's level 3 Digimon to its owner's hand.
//! Security: (none)
//!
//! - effect[0] `[On Play]`: reveal top 3, add 1 [Gaogamon]-name Digimon AND 1 blue Tamer (Q2065 —
//!   you MUST add as many as possible), then TRASH the rest (the owned reveal batch). The two
//!   clauses can overlap (a [Gaogamon] card could also be a blue Tamer? no — a Digimon vs a Tamer,
//!   so disjoint by card type), but to mirror the BT3-008 idiom and keep "two DISTINCT cards", this
//!   uses TWO sequential single-group picks excluding the first pick's offset. Q2064: either clause
//!   alone still adds.
//!
//! - effect[1] inherited `[When Attacking][Once Per Turn]`: if the controller has a Tamer in play,
//!   return 1 opponent level-3 Digimon to its owner's hand.

use crate::card_query::catalog::bt11_020 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_020::GROUP_GAOGAMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_020::GROUP_BLUE_TAMER;

use crate::decision::prompt::catalog::bt11_020::ADD_GAOGAMON_PROMPT;
use crate::decision::prompt::catalog::bt11_020::ADD_TAMER_PROMPT;
use crate::decision::prompt::catalog::bt11_020::RETURN_PICK;

fn gaogamon_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_GAOGAMON)
}
fn blue_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.printed_colors().contains(&Color::Blue)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: "add 1 [Gaogamon]-name Digimon and 1 blue Tamer" (each mandatory when
            // a candidate exists, Q2065) — "two distinct cards" is the window's unconditional cross-role
            // exclusion.
            let gao_offsets = offsets_where(&gaogamon_digimon);
            let tamer_offsets = offsets_where(&blue_tamer);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_GAOGAMON_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GAOGAMON.clone()),
                            eligible: gao_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TAMER_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_BLUE_TAMER.clone()),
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
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::Trash,
            }]))
        },
    ))
}

fn inherited_return_lv3(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer()) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-020",
    name: "ガオモン",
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
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have a Tamer in play, return 1 of your opponent's level 3 Digimon to its owner's hand.",
                "【アタック時】[ターンに1回]自分のテイマーがいるとき、Lv.3の相手のデジモン1体を手札に戻す。",
                "【攻擊時】［每回合1次］場上存在我方馴獸師時，將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]当我方的场上存在驯兽师时，将对方1只Lv.3的数码宝贝放回到其手牌中。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Gaogamon] in its name and 1 blue Tamer card among them to your hand. Trash the rest.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ガオガモン」を含むデジモンカードと青のテイマーカード1枚ずつを手札に加える。残りは破棄する。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中名稱包含「迦奧迦獸」的數碼寶貝卡和藍色馴獸師卡各1張加入手牌。廢除其餘卡片。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“加奥加兽”的数码宝贝卡牌和1张蓝色驯兽师卡牌加入手牌。剩余的卡牌丢弃。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_return_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAOGAMON: CardDef = CardDef {
        number: "T-GAO",
        name: "マッハガオガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 = Gaogamon + blue Tamer + filler → add both, trash the filler.
    #[test]
    fn adds_gaogamon_and_blue_tamer_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &GAOGAMON, &BLUE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-020".into()];
        // tail = top: Gaogamon (o0), blue Tamer (o1), filler (o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-BT".into(), "T-GAO".into()];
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
                .any(|card| card.number() == &"T-GAO".to_string()),
            "Gaogamon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BT".to_string()),
            "blue Tamer added"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the rest trashed"
        );
    }

    // [On Play] Q2064: only a blue Tamer revealed (no Gaogamon) → still add the Tamer.
    #[test]
    fn adds_only_tamer_when_no_gaogamon() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-020".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-BT".into()];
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
                // ONE window: the Gaogamon role is empty, the Tamer role takes the sole T-BT.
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
                .any(|card| card.number() == &"T-BT".to_string()),
            "blue Tamer added"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "fillers trashed"
        );
    }

    // inherited [When Attacking] with a Tamer in play returns an opponent level-3 Digimon.
    #[test]
    fn inherited_returns_opponent_lv3_with_tamer() {
        static LV3: CardDef = CardDef {
            number: "T-L3",
            name: "Lv3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GAOGAMON, &BLUE_TAMER, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-020", "T-GAO"])); // carrier over buried Gaomon
        g.players[0].battle.push(inst(2, &["T-BT"])); // a Tamer in play
        g.players[1].battle.push(inst(10, &["T-L3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 10),
            "level-3 opponent bounced"
        );
    }
}
