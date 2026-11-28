//! BT12-101 Vee Laser（エクスレイザー） — Blue Option, play cost 3.
//! Effect: [Main] Trash the top 3 digivolution cards of 1 of your opponent's Digimon. Then, if you
//!         have a green Digimon in play, you may play 1 level 4 or lower blue Digimon card with the
//!         [Free] trait from your hand without paying the cost.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//! - `[Main]` / `[Security]` share ONE run:
//!   1. "Trash the top 3 digivolution cards of 1 of your opponent's Digimon" — pick 1 opponent
//!      Digimon, `Op::TrashTopDigivolution{ count: 3 }` (the op trims top digivolution cards, stopping
//!      at the active top — it never trashes the form itself). No opponent Digimon → skip.
//!   2. "Then, IF you have a green Digimon in play, you MAY play 1 Lv.≤4 blue [Free] Digimon from your
//!      hand without paying the cost." Gated on a green field Digimon; a single optional "you may play
//!      1" → `common::play_one_card_from_zones_gated(&[Hand], blue_le4_free, gate)`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_101::TRASH_PICK;

/// A Lv.4-or-lower blue Digimon with the [Free] trait (the play-free candidate).
/// §2-3-2: [Free] is the attribute cell, which is a trait like the type cell — `base_traits` answers it.
fn blue_le4_free(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.has_color(Color::Blue)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt12_101::TRAIT_EXACT_1.matches(&d)
}

/// "a green Digimon in play" — a field Digimon (incl. battle egg, §4-3-1) whose colours include green.
fn green_digimon(d: &impl CardFacts) -> bool {
    d.has_color(Color::Green)
}

fn main_vee_laser(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PICK)?
        .map(|iid| Op::TrashTopDigivolution { iid, count: 3 })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        then_play_blue_free(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            then_play_blue_free(ctx)
        }))
    }
}

fn then_play_blue_free(ctx: &Ctx) -> RunResult {
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| green_digimon(d)) {
        return Ok(Outcome::Nothing);
    }
    common::play_one_card_from_zones_step(ctx, &[Zone::Hand], |d| blue_le4_free(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-101",
    name: "エクスレイザー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Trash the top 3 digivolution cards of 1 of your opponent's Digimon. Then, if you have a green Digimon in play, you may play 1 level 4 or lower blue Digimon card with the [Free] trait from your hand without paying the cost.",
                "【メイン】相手のデジモン1体の進化元を上から3枚破棄する。その後、緑の自分のデジモンがいるとき、自分の手札から、特徴に「フリー」を持つ青のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】從上面廢除對方1隻數碼寶貝的進化元卡3張。之後，場上存在我方綠色數碼寶貝時，從我方手牌中，1張擁有「自由種」特徵藍色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】丢弃对方1只数码宝贝最上方的3张进化源。此后，当我方的场上存在绿色数码宝贝时，可以从我方的手牌中，不支付费用登场1张拥有“自由”特征且等级不高于Lv.4的蓝色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_vee_laser(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_vee_laser(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue Lv.4 [Free] Digimon (the play-free target).
    static BLUE_FREE4: CardDef = CardDef {
        number: "T-BF4",
        name: "BlueFree4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // the attribute cell, as on every real [Free] card — §2-3-2 makes it a trait, so `base_traits` sees it.
        attribute: Attribute::Free,
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // [Main]: trash top 3 digivolution cards (a 4-deep stack keeps only its top) AND, with a green
    // Digimon, play the blue Lv.4 [Free] from hand for free.
    #[test]
    fn main_trashes_three_then_plays_blue_free_with_green() {
        let reg = Registry::new(vec![&CARD, &BLUE, &GREEN, &BLUE_FREE4, &BASE, &MID, &TOP]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-101".into(), "T-BF4".into()];
        g.players[0].battle.push(inst(1, &["T-BLUE"])); // §4-22 blue colour
        g.players[0].battle.push(inst(2, &["T-GREEN"])); // a green Digimon → enables play clause
        // A 4-card opponent stack: three under-cards below the top → trim the three → the top remains.
        g.players[1]
            .battle
            .push(inst(10, &["T-BASE", "T-MID", "T-MID", "T-TOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(e.game().players[1].battle[0].stack(), &["T-TOP"]);
                    assert_eq!(e.game().players[1].trash.len(), 3);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("alive");
        // "Trash the top 3 digivolution cards" trims the 3 digivolution cards nearest the top (T-MID,
        // T-MID, T-BASE), keeping the active TOP form (T-TOP) — the form is never a digivolution card.
        assert_eq!(
            foe.stack().len(),
            1,
            "all 3 digivolution cards trashed → only the active top remains"
        );
        assert_eq!(foe.stack_top().map(String::as_str), Some("T-TOP"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BF4")),
            "blue Lv.4 [Free] played for free (green Digimon present)"
        );
    }

    // Regression: "a green Digimon in play" is the Digimon's CURRENT colour. The
    // printed-blue source an effect made green (§2-2 gained colour, Q1728) IS green, so the
    // play-free clause is offered. (The printed read answered "blue" and skipped it.) The hand
    // candidate predicate (`blue_le4_free`) reads a LOOSE hand card, where current = printed —
    // no observable change there.
    #[test]
    fn main_offers_the_play_with_a_digimon_that_is_green_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &BLUE, &BLUE_FREE4]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-101".into(), "T-BF4".into()];
        let mut src = inst(1, &["T-BLUE"]); // printed BLUE (also the §4-22 source)
        src.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(src);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BF4")),
            "the source is green NOW ⇒ the blue Lv.4 [Free] was played for free"
        );
    }

    // [Main]: without a green Digimon, the play clause is skipped entirely (no gate offered).
    #[test]
    fn main_without_green_only_trashes() {
        let reg = Registry::new(vec![&CARD, &BLUE, &BLUE_FREE4, &BASE, &MID]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-101".into(), "T-BF4".into()];
        g.players[0].battle.push(inst(1, &["T-BLUE"])); // §4-22 blue, but NOT green
        g.players[1].battle.push(inst(10, &["T-BASE", "T-MID"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_yesno = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if matches!(kind, DecisionKind::YesNo) {
                saw_yesno = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(!saw_yesno, "no green Digimon ⇒ the play clause is skipped");
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            1,
            "the single digivolution card was trimmed"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BF4".to_string()),
            "the [Free] card stayed in hand"
        );
    }

    // [Security]: runs the [Main].
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLUE, &BASE, &MID]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BLUE"])); // p1 attacker
        g.players[1]
            .battle
            .push(inst(10, &["T-BASE", "T-MID", "T-MID"]));
        g.players[0].security = vec!["BT12-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            1,
            "[Security] trimmed the 2 digivolution cards"
        );
    }
}
