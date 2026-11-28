//! EX3-026 Aegisdramon（イージスドラモン） — Blue Digimon, Lv.7, DP 14000, play cost 14, Mega, [Cyborg], Vaccine, rarity SR.
//! Digivolve: Blue Lv.6, cost 4.
//! Effect: [When Digivolving] You may play 1 blue level 3 Digimon card, or 1 Digimon card with
//!         [Seadramon] in its name or with [Aqua] or [Sea Animal] in one of its traits from 1 of your
//!         blue Digimon's digivolution cards without paying the cost.
//!         [Opponent's Turn][Once Per Turn] When your opponent plays a Digimon, you may activate 1 of
//!         this Digimon's [When Digivolving] effects.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::ex3_026 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_026::ACTIVATE_GATE;
use crate::decision::prompt::catalog::ex3_026::PLAY_GATE;
use crate::decision::prompt::catalog::ex3_026::PLAY_PICK;

/// Whether an under-card def qualifies: a blue Lv.3 Digimon, OR a Digimon with [Seadramon] in its
/// name, OR a Digimon with [Aqua]/[Sea Animal] in a trait.
fn playable_under(d: LiveCard<'_>) -> bool {
    if d.printed_card_type() != CardType::Digimon {
        return false;
    }
    (d.printed_level().equal_to(3) && d.printed_colors().contains(&Color::Blue))
        || query::NAME_CONTAINS_SEADRAMON.matches(&d)
        || has_aqua_trait(&d, &crate::card_query::catalog::ex3_026::TRAIT_CONTAINS_1)
}

/// `(host, stack_index, card)` for every qualifying under-card sitting UNDER the top of one of the
/// controller's BLUE battle-area Digimon.
fn under_candidates(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        if !ctx
            .game
            .effective_colors(ctx.registry, &inst.iid())
            .contains(&Color::Blue)
        {
            continue;
        }
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if playable_under(d) {
                out.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    out
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let cands = under_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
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

/// `[Opponent's Turn][OPT]`: when the opponent plays a Digimon, you may re-activate 1 of this
/// Digimon's `[When Digivolving]` effects.
fn on_opponent_plays(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        // [Opponent's Turn] + "your opponent plays a Digimon".
        if ctx.game.turn() == ctx.controller || player != 1 - ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "you may activate …" — a labeled yes/no gate, then re-run the [When Digivolving] box.
    if !ctx.activation_gate(&ACTIVATE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me,
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-026",
    name: "イージスドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(6),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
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
                "[When Digivolving] You may play 1 blue level 3 Digimon card, or 1 Digimon card with [Seadramon] in its name or with [Aqua] or [Sea Animal] in one of its traits from 1 of your blue Digimon's digivolution cards without paying the cost.",
                "【進化時】青の自分のデジモン1体の進化元から、青のLv.3のデジモンカードか名称に「シードラモン」を含むか特徴に「水棲」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方1隻藍色數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡或名稱包含「超海龍獸」或含有「水棲」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方1只蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌或名称中包含“海龙兽”的数码宝贝卡牌或特征中包含“水栖”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】［ターンに1回］",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When your opponent plays a Digimon, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【相手のターン】［ターンに1回］相手のデジモンが登場したとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝登場時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【对方的回合】[每回合1次]当对方的数码宝贝登场时，可以发动此数码宝贝的1个【进化时】效果。",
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
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_opponent_plays(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE6: CardDef = CardDef {
        number: "T-B6",
        name: "Base6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A blue Lv.3 buried as an under-card (a play candidate).
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon to play on the opponent's turn (triggers the [Opponent's Turn] box).
    static OPP_DIGI: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: play a blue Lv.3 from a blue Digimon's digivolution cards for free.
    #[test]
    fn when_digivolving_plays_blue_l3_from_under() {
        let reg = Registry::new(vec![&CARD, &BASE6, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 8;
        g.next_iid = 50;
        // iid 1: a Blue Lv.6 source over a blue Lv.3 (T-B3) → Aegisdramon digivolves onto it.
        g.players[0].battle = vec![inst(1, &["T-B3", "T-B6"])];
        g.players[0].hand = vec!["EX3-026".into()];
        g.players[0].deck = vec!["T-B6".into(); 3]; // §8-1-3 digivolve draw
        let before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.len() > before,
            "the blue Lv.3 was played from digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3"))
        );
    }

    // [Opponent's Turn][OPT]: when the opponent plays a Digimon, Aegisdramon may re-activate its
    // [When Digivolving] box, playing a blue Lv.3 from its own digivolution cards for free.
    #[test]
    fn opponent_play_reactivates_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP_DIGI]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT (p1) is the turn player; p0 owns Aegisdramon
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3; // p1 has memory to play
        g.next_iid = 50;
        // p0 iid 1: Aegisdramon over a blue Lv.3 (its own digivolution card, a play candidate).
        g.players[0].battle = vec![inst(1, &["T-B3", "EX3-026"])];
        g.players[1].hand = vec!["T-OPP".into()];
        g.players[1].deck = vec!["T-OPP".into()];
        let before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        // p1 plays a Digimon → triggers p0's Aegisdramon [Opponent's Turn] box.
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The re-activated [When Digivolving] played the blue Lv.3 out from under Aegisdramon.
        assert!(
            c.players[0].battle.len() > before,
            "the re-activated [When Digivolving] played the blue Lv.3 from digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3"))
        );
    }
}
