//! BT11-023 Veemon（ブイモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Free, [Mini Dragon].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Veedramon] in its
//!         name and 1 blue Tamer card among them to your hand. Place the rest at the bottom of your
//!         deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When you play a blue Tamer, gain 1 memory.
//! Security: (none)
//!
//! References: Q2066, Q2067.

use crate::card_query::catalog::bt11_023 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_023::GROUP_VEEDRAMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_023::GROUP_BLUE_TAMER;

use crate::decision::prompt::catalog::bt11_023::ADD_TAMER_PROMPT;
use crate::decision::prompt::catalog::bt11_023::ADD_VEEDRAMON_PROMPT;

fn veedramon_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_1)
}
fn blue_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.printed_colors().contains(&Color::Blue)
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
            // ONE window: "add 1 [Veedramon]-name Digimon and 1 blue Tamer" (each mandatory when
            // a candidate exists, Q2067) — "two distinct cards" is the window's unconditional cross-role
            // exclusion.
            let vee_offsets = offsets_where(&veedramon_digimon);
            let tamer_offsets = offsets_where(&blue_tamer);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_VEEDRAMON_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_VEEDRAMON.clone()),
                            eligible: vee_offsets,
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
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_blue_tamer_memory_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Blue)) {
            return false;
        }
        true
    })
}

fn inherited_blue_tamer_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-023",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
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
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a blue Tamer, gain 1 memory.",
                "【自分のターン】[ターンに1回]青の自分のテイマーが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方藍色馴獸師登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，内存值+1。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Veedramon] in its name and 1 blue Tamer card among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ブイドラモン」を含むデジモンカードと青のテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中名稱包含「V龍獸」的數碼寶貝卡和藍色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“V龙兽”的数码宝贝卡牌和1张蓝色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    inherited_blue_tamer_memory_trigger,
                )),
                run: |ctx| inherited_blue_tamer_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEEDRAMON: CardDef = CardDef {
        number: "T-VEE",
        name: "エアロブイドラモン",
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

    // [On Play]: reveal 3 = Veedramon + blue Tamer + filler → add both, rest to deck bottom.
    #[test]
    fn adds_veedramon_and_blue_tamer_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &VEEDRAMON, &BLUE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-023".into()];
        // tail = top: Veedramon (o0), blue Tamer (o1), filler (o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-BT".into(), "T-VEE".into()];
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
                .any(|card| card.number() == &"T-VEE".to_string()),
            "Veedramon added"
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
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the rest to deck bottom"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "NOT trashed"
        );
    }

    // inherited [Your Turn][Once Per Turn]: playing a blue Tamer gains 1 memory.
    #[test]
    fn inherited_blue_tamer_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // carrier over a buried Veemon (inherited box).
        g.players[0].battle.push(inst(1, &["BT11-023", "T-FILL"]));
        g.players[0].hand = vec!["T-BT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // 10 - 2 (Tamer cost) + 1 (inherited) = 9.
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            9,
            "inherited +1 memory"
        );
    }

    // An aura that makes every friendly card ALSO blue on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static BLUE_AURA: CardDef = CardDef {
        number: "T-AURA-B",
        name: "Blue Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Blue)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "when you play a blue Tamer" is judged by the played Tamer's CURRENT
    // colour. A printed-red Tamer the board makes blue IS a blue Tamer — the memory fires. (The
    // printed read answered "red" and gained nothing.)
    #[test]
    fn inherited_gains_memory_for_a_tamer_that_is_blue_only_by_board_effect() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RT",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER, &BLUE_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-023", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-AURA-B"]));
        g.players[0].hand = vec!["T-RT".into()]; // printed RED
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            9,
            "the played Tamer is blue NOW ⇒ 10 − 2 + 1"
        );
    }
}
