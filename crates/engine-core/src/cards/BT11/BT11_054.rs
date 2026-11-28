//! BT11-054 Panjyamon（パンジャモン） — Green/Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Beastkin],
//! Vaccine.
//! Digivolve: Green/Blue Lv.4: Cost 3.
//! (Rule) Name: Also treated as [Leomon].
//! Effect: [When Digivolving] You may play 1 green or blue Tamer card with a play cost of 4 or less
//!         from your hand without paying the cost.
//! Inherited: [Your Turn][Once Per Turn] When you play another Digimon by an effect, 1 of your Digimon
//!            gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.)
//! Security: (none)
//!
//! - digivolve: "Green/Blue Lv.4 cost 3" = TWO single-colour OR lines (a Lv.4 of EITHER green or
//!   blue, cost 3) — the BT8/BT10 convention for a single 2-colour digivolve row.
//!
//! References: Q2087, §2-3-4-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_054::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt11_054::RUSH_PICK;

/// "a green or blue Tamer card with a play cost of 4 or less" — the free-play candidate (hand only).
fn cheap_green_blue_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (d.printed_colors().contains(&Color::Green) || d.printed_colors().contains(&Color::Blue))
        && d.is_play_cost_at_most(4)
}

fn play_cheap_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], cheap_green_blue_tamer, &PLAY_TAMER_GATE)
}

fn inherited_play_by_effect_rush(ctx: &Ctx) -> RunResult {
    // [Your Turn] only.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When you play ANOTHER Digimon by an effect": the played instance is yours and is NOT this
    // carrier (Q-none; "another" excludes self).
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || *iid == me {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // "1 of your Digimon gains ＜Rush＞ for the turn" — a labeled pick (always ≥1 target: the carrier).
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RUSH_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-054",
    name: "パンジャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    also_having: &["レオモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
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
                "[When Digivolving] You may play 1 green or blue Tamer card with a play cost of 4 or less from your hand without paying the cost.",
                "【進化時】自分の手札から、緑か青の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張綠色或藍色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张登场费用不高于4的绿色或蓝色驯兽师卡牌。",
            ),
        },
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
                "[Your Turn][Once Per Turn] When you play another Digimon by an effect, 1 of your Digimon gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.)",
                "【自分のターン】[ターンに1回]効果で他の自分のデジモンが登場したとき、このターンの間、自分のデジモン1体は≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。",
                "【我方回合】［每回合1次］我方其他數碼寶貝因效果而登場時，在這個回合，我方1隻數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝通过效果登场时，本回合中，我方的1只数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。",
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
                run: |ctx| play_cheap_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_play_by_effect_rush(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GB_TAMER: CardDef = CardDef {
        number: "T-GBT",
        name: "GBtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host whose [Main] plays the card UNDER it as a fresh Digimon (an effect-driven play) — so
    // the carrier observes "another Digimon played by an effect".
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayUnderCardAsDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                _ctx.game.test_reference(2),
                                0,
                            ),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // also_having (§2-3-4-4, Ver.4.1): chooseable by "[Leomon] in name" (contains) but NOT by a
    // bare-name [Leomon] reference (Q2087 / Q1848 — the contains-only primitive now exists).
    #[test]
    fn rule_alias_leomon_in_name() {
        assert!(
            test_name_contains(&CARD, "レオモン"),
            "[Leomon] in its name (contains)"
        );
        assert!(
            !test_name_is(&CARD, "レオモン"),
            "having-form never satisfies the exact-name read"
        );
    }

    // [When Digivolving]: play a green/blue cost-≤4 Tamer free.
    #[test]
    fn digivolving_plays_green_blue_tamer_free() {
        let reg = Registry::new(vec![&CARD, &GB_TAMER, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // green Lv.4 source
        g.players[0].hand = vec!["BT11-054".into(), "T-GBT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GBT")),
            "the green/blue Tamer was played free"
        );
    }

    // A red Tamer is not green/blue → not a candidate.
    #[test]
    fn red_tamer_not_a_candidate() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-054".into(), "T-RT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT")),
            "the red Tamer was not played"
        );
    }

    // inherited [Your Turn][OPT]: when ANOTHER Digimon is played by an effect, grant ＜Rush＞ to 1 of
    // your Digimon. Panjyamon (buried under a top) observes the HOST playing a fresh Digimon.
    #[test]
    fn inherited_play_by_effect_grants_rush() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        // iid 1: Panjyamon buried (inherited box live) under a filler top.
        g.players[0].battle.push(inst(1, &["BT11-054", "T-FILL"]));
        // iid 2: HOST with FILLER under it → its [Main] plays FILLER as a fresh Digimon (by effect).
        g.players[0].battle.push(inst(2, &["T-FILL", "T-HOST"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
                // grant Rush to Panjyamon's carrier (iid 1).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Rush),
            "1 of your Digimon gained ＜Rush＞ from the effect-play"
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
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
    }
}
