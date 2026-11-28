//! BT11-085 WaruSeadramon（ワルシードラモン） — Purple/Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Aquatic],
//! Virus.
//! Digivolve: Purple/Blue Lv.4: Cost 4.
//! Effect: [On Play][When Digivolving] You may play 1 purple or blue level 3 Digimon card from 1 of
//!         your purple or blue Digimon's digivolution cards without paying the cost.
//! Inherited: [All Turns][Once Per Turn] When you play a Digimon by an effect, gain 1 memory.
//! Security: (none)
//!
//! - digivolve: the printed Purple/Blue Lv.4 cost 4 line = TWO single-colour OR lines (Purple Lv.4
//!   cost 4 / Blue Lv.4 cost 4).
//!
//! References: Q2108, §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_085::CARD_PICK;
use crate::decision::prompt::catalog::bt11_085::PLAY_GATE;

fn purple_or_blue(d: &impl CardFacts) -> bool {
    d.has_color(Color::Purple) || d.has_color(Color::Blue)
}

/// A purple/blue Lv.3 Digimon (the under-card eligibility).
fn pb_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && purple_or_blue(&d)
}

/// The controller's purple/blue field Digimon that have ≥1 purple/blue Lv.3 Digimon under-card.
fn eligible_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            // host top must be a purple/blue (field) Digimon …
            let host_ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() && purple_or_blue(&d));
            if !host_ok {
                return false;
            }
            // … and it must have a purple/blue Lv.3 Digimon under-card (strictly below the top).
            inst.under_cards(ctx.registry)
                .any(|(_, d)| pb_lv3_digimon(d))
        })
        .map(|inst| inst.iid())
        .collect()
}

/// The `(stack_index, card)` purple/blue Lv.3 under-cards of `host` (strictly below the top).
fn pb_lv3_undercards(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    let Some(inst) = ctx.game.instance(&host) else {
        return Vec::new();
    };
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| pb_lv3_digimon(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect()
}

fn play_under(ctx: &ActivationCtx) -> RunResult {
    // "this" Digimon's own play/digivolve only (self-trigger semantics) is implicit — the
    // WhenPlayedOrYouDigivolve self-trigger already scopes to self; the body just reads the board.
    let cands: Vec<_> = eligible_hosts(ctx)
        .into_iter()
        .flat_map(|host| {
            pb_lv3_undercards(ctx, host.clone())
                .into_iter()
                .map(move |(slot, card)| (host.clone(), slot, card))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (1, 1),
                &CARD_PICK,
            ),
        )?;
        let Some(selected) = picked.first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_play_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-085",
    name: "ワルシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When you play a Digimon by an effect, gain 1 memory.",
                "【お互いのターン】[ターンに1回]効果で自分のデジモンが登場したとき、メモリー+1。",
                "【雙方回合】［每回合1次］我方數碼寶貝因效果登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当我方的数码宝贝通过效果登场时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may play 1 purple or blue level 3 Digimon card from 1 of your purple or blue Digimon's digivolution cards without paying the cost.",
                "【登場時】【進化時】紫か青の自分のデジモン1体の進化元から、紫か青のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方1隻紫色或藍色數碼寶貝的進化元中，1張紫色或藍色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方1只紫色或蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的紫色或蓝色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_under(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_play_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE_HOST: CardDef = CardDef {
        number: "T-PH",
        name: "PurpleHost",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A BLUE Lv.3 under-card (Q2108: blue under a purple host is fine).
    static BLUE_LV3: CardDef = CardDef {
        number: "T-BL3",
        name: "BlueLv3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] (played from hand): Q2108 — play a BLUE Lv.3 under-card from a PURPLE host for free.
    #[test]
    fn on_play_plays_blue_lv3_from_purple_host() {
        let reg = Registry::new(vec![&CARD, &PURPLE_HOST, &BLUE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // a purple host (iid 1) with a blue Lv.3 under-card at stack_index 0.
        g.players[0].battle.push(inst(1, &["T-BL3", "T-PH"]));
        g.players[0].hand = vec!["BT11-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // host
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the blue under-card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BL3".to_string()]),
            "the blue Lv.3 under-card was played as a fresh Digimon from the purple host"
        );
        // The host kept only its top.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-PH".to_string()],
            "the host kept only its top card"
        );
    }

    // No purple/blue Lv.3 under-card → nothing happens (the gate isn't reached).
    #[test]
    fn no_eligible_undercard_no_play() {
        let reg = Registry::new(vec![&CARD, &PURPLE_HOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // purple host with only a GREEN Lv.3 under-card → no eligible host.
        g.players[0].battle.push(inst(1, &["T-FILL", "T-PH"]));
        g.players[0].hand = vec!["BT11-085".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no purple/blue Lv.3 under-card ⇒ no prompt"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-FILL".to_string(), "T-PH".to_string()]),
            "the green under-card stays under the host"
        );
    }

    static HOST85: CardDef = CardDef {
        number: "T-HOST85",
        name: "Hostmon85",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PLAYER85: CardDef = CardDef {
        number: "T-PLY85",
        name: "Playmon85",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(ctx.controller).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // inherited [All Turns][OPT] `When::WhenPlayedByEffect`: WaruSeadramon must be BURIED for
    // ActiveAt::Inherited to be live. An effect-driven Digimon play gains 1 memory.
    #[test]
    fn inherited_gains_memory_on_effect_driven_play() {
        let reg = Registry::new(vec![&CARD, &HOST85, &PLAYER85, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT11-085", "T-HOST85"]));
        g.players[0].battle.push(inst(2, &["T-PLY85"]));
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "inherited box gained 1 memory when a Digimon was played by an effect"
        );
    }
}
