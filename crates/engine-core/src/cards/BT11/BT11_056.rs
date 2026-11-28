//! BT11-056 Jijimon（ジジモン） — Green Digimon, Lv.6, DP 11000, play cost 11, Mega, [Ancient], Vaccine.
//! Digivolve: Green/Black Lv.5: Cost 3.
//! Effect: [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Tamer card among
//!           them without paying the cost. Place the rest at the top or bottom of your deck in any
//!           order.
//!         [When Attacking][Once Per Turn] For each green or black Tamer you have in play, reveal 1
//!           card from the top of your deck. You may play any number of green or black Digimon cards
//!           whose total play costs add up to 10 or less among them without paying the costs. Place
//!           the rest at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: "Green/Black Lv.5 cost 3" = TWO single-colour OR lines.
//!
//! - effect[0] `[When Digivolving]`: an owned public reveal, optional Tamer play, then the player
//!   chooses top/bottom destinations for the remaining cards. No hand waypoint or early return.
//!
//! - effect[1] `[When Attacking][Once Per Turn]`: reveal N cards from the top where N = the
//!   controller's green-or-black Tamer count (Q2090: a 2-colour green+black Tamer counts as 1 Tamer
//!   — count distinct Tamer INSTANCES, not colours). Then "play any number of green/black DIGIMON
//!   whose total play costs ≤ 10 free" (Q2089: any number, intentionally fewer / empty allowed) — the
//!   BT11-044 sum-capped reveal-and-play idiom (the pick enforces COUNT only, so the printed
//!   play-cost SUM ≤ 10 is re-validated). The rest go to the deck bottom.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_056::PLAY_DIGIMON_PICK;
use crate::decision::prompt::catalog::bt11_056::PLAY_TAMER_GATE;

/// "green or black Tamer you have in play" count (Q2090: distinct Tamer INSTANCES that are green OR
/// black — a 2-colour green+black Tamer is still 1 Tamer). Excludes face-down cards.
fn green_black_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Green) || d.has_color(Color::Black))
            })
        })
        .count()
}

/// "a green or black Digimon card" — the box2 play-from-revealed candidate (cost cap re-validated).
fn green_or_black_digimon(c: &impl CardFacts) -> bool {
    c.is_digimon_card() && (c.has_color(Color::Green) || c.has_color(Color::Black))
}

fn when_digivolving_reveal_play_tamer(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let reveal = ctx.revealed(&batch.clone());
            let chosen = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(
                    ctx,
                    &reveal,
                    |d| d.is_tamer_card(),
                    0,
                    1,
                    &PLAY_TAMER_GATE,
                ),
            )?;
            let Some(&offset) = chosen.first() else {
                return return_owned_revealed_top_or_bottom(ctx, batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                move |ctx, _| return_owned_revealed_top_or_bottom(ctx, batch),
            ))
        },
    ))
}

fn when_attacking_reveal_play_digimon(ctx: &Ctx) -> RunResult {
    let n = green_black_tamer_count(ctx);
    if n == 0 {
        return Ok(Outcome::Nothing); // no green/black Tamer → reveal nothing
    }
    Ok(Outcome::reveal(
        ctx.controller,
        n.min(u8::MAX as usize) as u8,
        RevealRemainder::DeckBottom,
        play_attacking_reveal,
    ))
}

fn play_attacking_reveal(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // "any number whose total play cost ≤ 10" (Q2089). The pick enforces only COUNT, so re-validate
    // the printed play-cost SUM ≤ 10 (an over-cap answer re-raises the pick).
    let chosen_offsets: Vec<DeckOffset> = loop {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Deck,
            pick_cards_from_revealed_where(
                ctx,
                &reveal,
                // Ruling 57 (1): a card with NO play cost cannot be an ADDEND of a play-cost total
                // (Q856 / the isomorphic Q2807 level sum), so it is not a candidate at all.
                |r| green_or_black_digimon(r) && r.play_cost().exists(),
                0,
                reveal.len() as u8,
                &PLAY_DIGIMON_PICK,
            ),
        )?;
        // `Option`-summed: a cost-less member invalidates the subset instead of costing 0.
        let sum: CardNumber<i32> = picked
            .iter()
            .filter_map(|&o| revealed_at(&reveal, o))
            .map(|r| r.play_cost())
            .sum();
        if sum.matches(|s| s <= 10) {
            break picked;
        }
        // sum > 10: loop → re-ask (the rejected answer was consumed by the `?` above).
    };
    let mut ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: chosen_offsets
            .into_iter()
            .map(|offset| PlaySource::Revealed {
                batch: batch.clone(),
                offset,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: Vec::new(),
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-056",
    name: "ジジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT],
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
                "[When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Tamer card among them without paying the cost. Place the rest at the top or bottom of your deck in any order.",
                "【進化時】自分のデッキの上から3枚オープンする。その中のテイマーカード1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの上か下だけに戻す。",
                "【進化時】從我方卡組最上面翻開3張卡片。其中1張馴獸師卡不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組上面或下面。",
                "【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中的1张驯兽师卡牌。剩余的卡牌可自选顺序仅放回到卡组最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] For each green or black Tamer you have in play, reveal 1 card from the top of your deck. You may play any number of green or black Digimon cards whose total play costs add up to 10 or less among them without paying the costs. Place the rest at the bottom of your deck in any order.",
                "【アタック時】[ターンに1回]緑か黒の自分のテイマー1体ごとに、自分のデッキの上から1枚オープンする。その中の緑か黒のデジモンカードを登場コスト合計10までコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。",
                "【攻擊時】［每回合1次］我方每有1隻綠色或黑色馴獸師，從我方卡組最上面翻開1張卡片。其中綠色或黑色的數碼寶貝卡在登場消耗值合計10以內不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
                "【攻击时】[每回合1次]我方的场上每存在1张绿色或黑色驯兽师，翻开我方卡组最上方的1张卡牌。可以不支付费用登场其中登场费用合计最多为10的绿色或黑色数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| when_digivolving_reveal_play_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_reveal_play_digimon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GB_TAMER: CardDef = CardDef {
        number: "T-GBT",
        name: "GBtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black], // Q2090: still 1 Tamer
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // a green Lv.3 Digimon, play cost 3 — a box2 candidate.
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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

    // box1 [When Digivolving]: reveal 3, play the revealed Tamer for free, rest → deck bottom.
    #[test]
    fn digivolving_reveals_and_plays_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // green Lv.5 source
        g.players[0].hand = vec!["BT11-056".into()];
        // deck (tail=top): the §8-1-3 digivolve draw pops the very top first → put a filler there,
        // then revealed 3 below it: TAMER(o0), FILL(o1), FILL(o2).
        g.players[0].deck = vec![
            "T-SRC".into(),
            "T-FILL".into(),
            "T-TM".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut returned = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-TM")),
                        "the Tamer entered before choosing rest destinations"
                    );
                    assert!(e.game().players[0].deck.is_empty());
                    assert_eq!(options, ["T-FILL", "T-SRC"]);
                    assert_eq!(roles.len(), 2);
                    returned += 1;
                    e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            returned, 1,
            "both remaining public cards and their destinations share one choice"
        );
        assert_eq!(e.committed().players[0].deck, vec!["T-SRC", "T-FILL"]);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TM")),
            "the revealed Tamer was played free"
        );
    }

    // box2 [When Attacking][OPT]: with 1 green+black Tamer (Q2090 = 1) reveal exactly 1 card, then
    // play it if a green/black Digimon ≤10. Reveal count = Tamer count, NOT 2 for a 2-colour Tamer.
    #[test]
    fn attacking_reveals_one_per_tamer_two_colour_counts_as_one() {
        let reg = Registry::new(vec![&CARD, &GB_TAMER, &GREEN3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        // Jijimon attacker (unsuspended, played a prior turn so it can attack).
        let mut atk = inst(1, &["BT11-056"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["T-GBT"])); // 1 green+black Tamer
        // deck tail=top: only the SINGLE top card is revealed (1 Tamer). Put GREEN3 on top.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-G3".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // box2: candidate list = [GREEN3] (the single revealed green Digimon). Play it.
                DecisionKind::ChooseCards { options, .. } => {
                    // Only 1 card revealed (1 Tamer) → at most 1 candidate offered.
                    assert!(options.len() <= 1, "exactly 1 card revealed for 1 Tamer");
                    e.answer_choice(Answer::Indices((0..options.len()).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // GREEN3 was played → it left the deck; the deck shrank by exactly 1 (1 revealed, played).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G3")),
            "the single revealed green Digimon was played"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "exactly 1 card revealed (1 Tamer)"
        );
    }

    // Regression: "each green or black Tamer you have in play" counts CURRENT colour — a
    // printed-red Tamer an effect made green (§2-2 gained colour, Q1728) IS a green Tamer, so 1
    // card is revealed and the green Digimon on top is playable. (The printed read counted 0 and
    // revealed nothing.)
    #[test]
    fn attacking_reveals_one_for_a_tamer_that_is_green_only_by_effect() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RT",
            name: "Redtamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &GREEN3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        let mut atk = inst(1, &["BT11-056"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        let mut tamer = inst(2, &["T-RT"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-G3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G3")),
            "the Tamer is green NOW ⇒ 1 card revealed ⇒ the green Digimon was played"
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
    }
}
