//! EX2-032 Strikedramon（ストライクドラモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Dragonkin].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] [When Digivolving] Reveal the top 4 cards of your deck. Add 1 black Tamer card among
//!            them to your hand. Place the remaining cards at the bottom of your deck in any order.
//! [Inherited] [When Attacking][Once Per Turn] If you have 2 or more black Tamers in play, gain 1
//!            memory.
//! [Security] (none)
//!
//! References: Q3324.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_032::GROUP_BLACK_TAMER;

use crate::decision::prompt::catalog::ex2_032::ADD_TAMER;

/// A black Tamer card (printed colours include Black).
fn is_black_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.printed_colors().contains(&Color::Black)
}

/// The number of the controller's battle-area black Tamers (instances whose top card
/// is a black Tamer). Static read (no effective-colour recursion for an off-field-neutral Tamer top).
fn black_tamers_in_play<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> usize {
    let registry = registry.read_registry();

    game.battle(player)
        .filter(|i| top_card_def(game, registry, i.iid()).is_some_and(|d| is_black_tamer(&d)))
        .count()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, is_black_tamer);
            let to_hand_offsets = if eligible.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_BLACK_TAMER.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                    &ADD_TAMER,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_attack_gain_memory(ctx: &Ctx) -> RunResult {
    if black_tamers_in_play(ctx.game, ctx.registry, ctx.controller) < 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-032",
    name: "ストライクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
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
                "[When Digivolving] Reveal the top 4 cards of your deck. Add 1 black Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【進化時】自分のデッキの上から4枚オープンする。その中の黒のテイマーカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【進化時】從我方卡組最上面翻開4張卡片。將其中1張黑色馴獸師卡加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【进化时】翻开我方卡组最上方的4张卡牌。将其中的1张黑色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 2 or more black Tamers in play, gain 1 memory.",
                "【アタック時】［ターンに1回］黒の自分のテイマーが2体以上いるとき、メモリー+1。",
                "【攻擊時】［每回合1次］場上存在我方黑色馴獸師2隻以上時，記憶體+1。",
                "【攻击时】[每回合1次]当我方的场上存在2张或更多黑色驯兽师时，内存值+1。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLACK_TAMER: CardDef = CardDef {
        number: "T-BTAM",
        name: "Blacktamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: reveal top 4, add the one black Tamer, rest to deck bottom.
    #[test]
    fn when_digivolving_adds_black_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC, &BLACK_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX2-032".into()];
        // top → bottom: FILL, BLACK_TAMER, FILL, FILL, then a draw-1 filler (tail = top, drawn first).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-BTAM".into(),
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
                    // The lone black Tamer must be the eligible offset.
                    let elig = &groups[0].eligible;
                    e.answer_choice(Answer::Indices(vec![elig[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BTAM"),
            "the black Tamer was added to hand"
        );
    }

    // Inherited box (effect index 1) end-to-end: buried under a carrier, attacking with 2 black
    // Tamers in play gains exactly 1 memory (Q3324 — a flat 1, not scaled).
    #[test]
    fn inherited_attack_gains_one_memory_with_two_black_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC, &BLACK_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-032", "T-SRC"])); // EX2-032 = digivolution card
        g.players[0].battle.push(inst(2, &["T-BTAM"]));
        g.players[0].battle.push(inst(3, &["T-BTAM"]));
        let mut suspended = inst(10, &["T-FILL"]); // attack a Digimon: no security check to unwind
        suspended.suspended = true;
        g.players[1].battle.push(suspended);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert_eq!(e.committed().memory, 4, "the inherited box gained 1 memory");
    }

    // One black Tamer: the same attack gains nothing.
    #[test]
    fn inherited_attack_gains_nothing_with_one_black_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC, &BLACK_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX2-032", "T-SRC"]));
        g.players[0].battle.push(inst(2, &["T-BTAM"]));
        let mut suspended = inst(10, &["T-FILL"]);
        suspended.suspended = true;
        g.players[1].battle.push(suspended);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert_eq!(e.committed().memory, 3, "below 2 black Tamers ⇒ no memory");
    }

    // The inherited memory gate reads ≥2 black Tamers in play.
    #[test]
    fn black_tamer_count_gate() {
        let reg = Registry::new(vec![&CARD, &BLACK_TAMER, &FILL]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BTAM"]));
        assert_eq!(
            black_tamers_in_play(crate::CardBoard::test_full(&g, 0), &reg, 0),
            1,
            "one black Tamer"
        );
        g.players[0].battle.push(inst(2, &["T-BTAM"]));
        assert_eq!(
            black_tamers_in_play(crate::CardBoard::test_full(&g, 0), &reg, 0),
            2,
            "two black Tamers → gate opens"
        );
        g.players[0].battle.push(inst(3, &["T-FILL"])); // a Digimon, not a Tamer
        assert_eq!(
            black_tamers_in_play(crate::CardBoard::test_full(&g, 0), &reg, 0),
            2,
            "the Digimon is not counted"
        );
    }
}
