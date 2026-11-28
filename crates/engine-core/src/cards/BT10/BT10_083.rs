//! BT10-083 Minervamon（ミネルヴァモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega, Virus,
//! [Shaman]/[Olympos XII].
//! Digivolve: Purple 3 from Lv.5.
//! Effect:
//!   ＜Retaliation＞
//!   [Opponent's Turn] When an opponent plays a Digimon, you may play 1 level 4 or lower purple
//!     Digimon card from your trash without paying its play cost. Any [On Play] effects on Digimon
//!     played by this effect don't activate.
//!   [On Deletion] If your opponent has 2 or fewer Digimon in play, you may play 1 purple level 5 or
//!     lower Digimon card or 1 [Mervamon] from your trash without paying its play cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Retaliation＞: printed property.
//! - effect[0] `[Opponent's Turn]` `When::AnyPlayed` (A4 broadcast): gate player==opponent + on the
//!   opponent's turn; optional gated free play from trash of a purple Lv≤4 Digimon, with
//!   `trigger_on_play: false` ("[On Play] effects … don't activate").
//! - effect[1] `[On Deletion]`: gate "opponent has ≤2 Digimon in play"; optional gated free play from
//!   trash of (purple Lv≤5 Digimon) OR (a [Mervamon]-name Digimon) — an OR over names the AND-only
//!   filter can't express, so it pairs a custom predicate with the shared gated-play helper.

use crate::card_query::catalog::bt10_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_083::ON_DEL_GATE;
use crate::decision::prompt::catalog::bt10_083::ON_OPP_PLAY_GATE;
use crate::decision::prompt::catalog::bt10_083::ON_OPP_PLAY_PICK;

/// "1 purple level 5 or lower Digimon card OR 1 [Mervamon]" — the OR an AND-only filter can't express.
fn purple_le5_or_mervamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && ((d.printed_colors().contains(&Color::Purple) && d.is_level_at_most(5))
            || query::NAME_EXACT_MERVAMON.matches(&d))
}

fn on_opp_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    if !ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        if *player == ctx.controller {
            return false; // "when an OPPONENT plays a Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    // optional free play from trash; "[On Play] effects don't activate" → build the op with
    // trigger_on_play: false (the shared helper sets it true, so author it here).
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Purple)
                    && d.is_level_at_most(4)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ON_OPP_PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .map(|&i| ctx.game.trash(p)[i].clone())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &ON_OPP_PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: false, // "Any [On Play] effects … don't activate"
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    // "If your opponent has 2 or fewer Digimon in play": count the opponent's field Digimon.
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon()).len();
    if opp_digimon > 2 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le5_or_mervamon, &ON_DEL_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT10-083",
    name: "ミネルヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    properties: &[Property::Retaliation],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If your opponent has 2 or fewer Digimon in play, you may play 1 purple level 5 or lower Digimon card or 1 [Mervamon] from your trash without paying its play cost.",
                "【消滅時】相手のデジモンが2体以下のとき、自分のトラッシュから、紫のLv.5以下のデジモンカードか「メルヴァモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】對方的數碼寶貝2隻以下時，從我方廢卡區中，1張紫色Lv.5以下的數碼寶貝卡或「梅爾瓦獸」不需耗費消耗值即可登場。",
                "【消灭时】当对方的数码宝贝不多于2只时，可以从我方废弃区中不支付费用登场1张等级不高于Lv.5的紫色数码宝贝卡牌或“梅尔瓦兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent plays a Digimon, you may play 1 level 4 or lower purple Digimon card from your trash without paying its play cost. Any [On Play] effects on Digimon played by this effect don't activate.",
                "【相手のターン】相手のデジモンが登場したとき、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【對方回合】對方的數碼寶貝登場時，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【对方的回合】当对方的数码宝贝登场时，可以从我方废弃区中不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opp_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE4: CardDef = CardDef {
        number: "T-PUR4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // an [On Play] canary draw — must NOT fire under Minervamon's effect (trigger_on_play false)
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn → Minervamon (p0) is on its [Opponent's Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn opp_play_plays_purple_from_trash_no_on_play() {
        let reg = Registry::new(vec![&CARD, &PURPLE4, &OPP]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-083")); // Minervamon (p0)
        g.players[0].trash = vec!["T-PUR4".into()];
        g.players[0].deck = vec!["T-PUR4".into(); 3]; // would-draw source for the canary
        g.players[1].hand = vec!["T-OPP".into()];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUR4")),
            "played a purple Lv≤4 Digimon from trash for free"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "the played Digimon's [On Play] did NOT activate (no draw)"
        );
    }

    #[test]
    fn on_deletion_plays_when_opp_has_two_or_fewer() {
        // p0's turn, Minervamon deleted by an effect; opponent has 2 Digimon → may play from trash.
        let mut g = game();
        g.turn = 0; // p0's turn
        g.memory = 5;
        // a deleter that deletes a chosen Digimon
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(
                            match ctx.pick_digimon(
                                crate::FilterData::any_digimon().min_dp(11000),
                                false,
                            )? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE4, &OPP, &DEL]);
        g.players[0].battle.push(on_field(1, "T-DEL"));
        g.players[0].battle.push(on_field(2, "BT10-083"));
        g.players[0].trash = vec!["T-PUR4".into()];
        g.players[1].battle.push(on_field(10, "T-OPP"));
        g.players[1].battle.push(on_field(11, "T-OPP")); // opp has exactly 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) { 2 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUR4")),
            "played a purple Lv≤5 Digimon from trash on deletion (opp had ≤2 Digimon)"
        );
    }
}
