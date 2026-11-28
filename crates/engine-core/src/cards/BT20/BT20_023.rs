//! BT20-023 Coredramon（コアドラモン） — Digimon / Blue·Red / Lv.4 / DP 5000 / play 5 / Champion / Vaccine / [Dragon].
//! Digivolve: Blue+Red Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Dracomon] in name: Cost 2
//!         ＜Jamming＞
//!         [Your Turn] When any of your green Digimon with [Dracomon] or [Examon] in their texts are
//!           played, this Digimon may digivolve into [Wingdramon] in the hand with the digivolution
//!           cost reduced by 2.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: Q4312 — the [Your Turn] effect triggers on playing any of YOUR green Digimon with [Dracomon] OR
//!   [Examon] in its TEXT. Q4313 — "X in its text" = name / traits / effects / inherited / (Rule) /
//!   digivolution & DNA & DigiXros & burst & App Fusion & Link & Assembly requirements (a §2-3 text
//!   reference, not only the name).

use crate::card_query::catalog::bt20_023 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_023::DV_GATE;
use crate::decision::prompt::catalog::bt20_023::DV_TARGET;

fn on_green_dracomon_text_play_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        let p = ctx.controller;
        // [Your Turn] + "any of YOUR ... Digimon".
        if ctx.game.turn() != p || player != p {
            return false;
        }
        // The PLAYED Digimon must be GREEN and "have [Dracomon] or [Examon] in its text" (Q4313 for
        // what counts as the text; §4-23-2 for whose it is — the played Digimon's own top card).
        let is_green = ctx
            .all_digimons(Filter::your_digimon().color(Color::Green))
            .contains(iid);
        if !is_green
            || !crate::card_query::catalog::bt20_023::TEXT_DRACOMONEXAMON.matches_top(
                ctx.game,
                ctx.registry,
                iid,
            )
        {
            return false;
        }
        true
    })
}

fn on_green_dracomon_text_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Hand [Wingdramon] cards whose printed line ACCEPTS this carrier (so the digivolve lands).
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 2 },
        |d| query::NAME_EXACT_WINGDRAMON.matches(&d),
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &DV_TARGET)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt20_023::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Your Turn]` `Scope::This`: +2000 DP while it is the controller's turn (static read).
fn inherited_your_turn_dp_condition(pctx: &PersistentCtx) -> bool {
    let _ = pctx;
    true
}

pub static CARD: CardDef = CardDef {
    number: "BT20-023",
    name: "コアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // Printed "Blue/Red Lv.3 cost 3" = §4-24 OR → two single-colour lines (NOT one AND line).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Dracomon] in name: Cost 2.
        DigivolveReq {
            name: Some("ドラコモン"),
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON],
    properties: &[Property::Jamming],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When any of your green Digimon with [Dracomon] or [Examon] in their texts are played, this Digimon may digivolve into [Wingdramon] in the hand with the digivolution cost reduced by 2.",
            "【自分のターン】「ドラコモン」/「エグザモン」の記述がある緑の自分のデジモンが登場したとき、このデジモンを手札の「ウイングドラモン」に支払う進化コスト-2で進化できる。",
            "【我方回合】我方有記載「天龍獸」/「艾克薩獸」綠色的數碼寶貝登場時，此數碼寶貝可以耗費進化消耗值-2進化成手牌中的「翼龍獸」。",
            "【我方的回合】当我方记述有“龙仔兽”/“艾可萨兽”的绿色数码宝贝登场时，可以将此数码宝贝以需支付的进化费用-2进化成手牌中的“翼龙兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(
                on_green_dracomon_text_play_trigger,
            )),
            run: |ctx| on_green_dracomon_text_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_your_turn_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRACOMON: CardDef = CardDef {
        number: "T-DRACO",
        name: "ドラコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green Digimon with [Dracomon] in its NAME (so its text references the token) to PLAY = the trigger.
    static GREEN_DRACO: CardDef = CardDef {
        number: "T-GDRACO",
        name: "Greenドラコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A green Digimon WITHOUT [Dracomon]/[Examon] in its text (must NOT trigger).
    static GREEN_PLAIN: CardDef = CardDef {
        number: "T-GPLAIN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The hand [Wingdramon] target with a line accepting a Lv.4 [Dragon] source (cost 5).
    static WINGDRAMON: CardDef = CardDef {
        number: "T-WING",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DRAGON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_jamming_and_inherited_dp() {
        let reg = Registry::new(vec![&CARD, &DRACOMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 10;
        // iid 1: Coredramon ON TOP → printed ＜Jamming＞ live (a top-card `Property`).
        g.players[0].battle.push(inst(1, &["T-DRACO", "BT20-023"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "printed ＜Jamming＞"
        );
        // iid 2: Coredramon BURIED (under a Dracomon top) → its `ActiveAt::Inherited` box is live,
        // granting +2000 DP on its controller's turn. (The inherited box does NOT fire while the
        // card is the top, so Jamming-top and inherited-DP-buried can't coexist on one stack.)
        g.players[0].battle.push(inst(2, &["BT20-023", "T-DRACO"]));
        let mods = crate::collect_modifiers(&g, &reg, 2);
        assert!(
            mods.iter().any(|m| matches!(m, Modifier::Dp(2000))),
            "inherited +2000 on your turn"
        );
    }

    // [Your Turn]: playing a green [Dracomon]-text Digimon lets Coredramon digivolve into a hand
    // [Wingdramon] with cost −2 (line cost 5 − 2 = 3 paid).
    #[test]
    fn green_dracomon_play_digivolves_into_wingdramon_reduced() {
        let reg = Registry::new(vec![&CARD, &DRACOMON, &GREEN_DRACO, &WINGDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        // iid 1: Coredramon (the digivolve subject) over a Dracomon.
        g.players[0].battle.push(inst(1, &["T-DRACO", "BT20-023"]));
        g.players[0].hand = vec!["T-GDRACO".into(), "T-WING".into()];
        g.players[0].deck = vec!["T-DRACO".into(); 3]; // §8-1-3 digivolve draw
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // Play the green [Dracomon]-text Digimon (idx 0) → triggers Coredramon's observer.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut opted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-WING"),
            "Coredramon digivolved into the hand [Wingdramon]"
        );
        // GREEN_DRACO cost 0 + (line 5 − 2 = 3) paid → net −3 memory.
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 3,
            "the digivolution cost 5 was reduced by 2 → 3 paid"
        );
    }

    // A green Digimon WITHOUT [Dracomon]/[Examon] text must NOT offer the digivolve.
    #[test]
    fn green_non_dracomon_text_play_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &DRACOMON, &GREEN_PLAIN, &WINGDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DRACO", "BT20-023"]));
        g.players[0].hand = vec!["T-GPLAIN".into(), "T-WING".into()];
        g.players[0].deck = vec!["T-DRACO".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "a green play with no [Dracomon]/[Examon] text must not offer the digivolve"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("BT20-023"),
            "no digivolve"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-WING"),
            "the [Wingdramon] stays in hand"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. [Dracomon]/[Examon] printed on a BURIED digivolution
    /// card is that card's text, so this card's gate does not see it; the same card on top does.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        let reg = Registry::new(vec![&CARD, &GREEN_DRACO, &GREEN_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GDRACO", "T-GPLAIN"]));
        g.players[0].battle.push(inst(2, &["T-GPLAIN", "T-GDRACO"]));
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::DracomonExamon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                1
            ),
            "buried only — that text belongs to the digivolution card"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::DracomonExamon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                2
            ),
            "the top prints it"
        );
    }
}
