//! BT20-078 Reapermon（ゴクモン） — Digimon / Purple·Black / Lv.6 / DP 11000 / play 11 / Mega / Virus / [Cyborg].
//! Digivolve: Purple·Black Lv.5: Cost 3 (a 2-colour card = two single-colour OR lines, §4-24).
//! [Effect]
//!   ＜Collision＞ ＜Blocker＞
//!   [All Turns] [Once Per Turn] When effects digivolve your opponent's Digimon, ＜De-Digivolve 1＞ 1 of
//!     your opponent's Digimon.
//!   [On Deletion] Delete 1 of your opponent's play cost 4 or lower Digimon or Tamers.
//!   (Rule) Trait: Has [Ghost] Type.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4401 — a [When Digivolving] effect on the opponent's just-digivolved Digimon and THIS card's
//!   [All Turns] effect trigger SIMULTANEOUSLY, so the turn player activates theirs first.
//!   Q4402 — the [All Turns] triggers when an EFFECT digivolves the opponent's Digimon.
//!
//! References: §16-30.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_078::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt20_078::DELETE_PICK;

/// `[All Turns][OPT]`: when an effect digivolves the opponent's Digimon, ＜De-Digivolve 1＞ 1 of your
/// opponent's Digimon.
fn on_opponent_digivolved(ctx: &Ctx) -> RunResult {
    let Event::OpponentDigivolvedOrStackAddedTo { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The digivolved Digimon must be the opponent's (the observer is broadcast; guard the owner).
    if owner == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

/// The opponent's non-facedown battle Digimon AND Tamers with effective play cost ≤ 4 (the
/// [On Deletion] delete candidates).
fn opp_le4_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    let mut out: Vec<Iid> = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let is_dt = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            if !is_dt {
                continue;
            }
            // Q843: no play cost ⇒ not "play cost 4 or less".
            if ctx
                .game
                .effective_play_cost(ctx.registry, &inst.iid())
                .matches(|c| c <= 4)
            {
                out.push(inst.iid());
            }
        }
    }
    out
}

/// `[On Deletion]`: delete 1 opponent play-cost-≤4 Digimon or Tamer.
fn on_deletion(ctx: &Ctx) -> RunResult {
    let cands = opp_le4_digimon_or_tamers(ctx);
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-078",
    name: "ゴクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Black]).
        DigivolveReq {
            colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::CYBORG],
    rule_traits: &["ゴースト型"],
    properties: &[Property::Collision, Property::Blocker],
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
                "[On Deletion] Delete 1 of your opponent's play cost 4 or lower Digimon or Tamers.",
                "【消滅時】登場コスト4以下の相手のデジモン/テイマー1体を消滅させる。",
                "【消滅時】消滅對方1隻登場消耗值4以下的數碼寶貝/馴獸師。",
                "【消灭时】消灭对方1只登场费用不高于4的数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects digivolve your opponent's Digimon, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]相手のデジモンが効果で進化したとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］對方數碼寶貝因效果進化時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当对方的数码宝贝通过效果进化时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenOpponentDigivolvesOrStackAdded,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_digivolved(ctx),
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

    // An opponent Lv.4 Digimon (the de-digivolve target / digivolve product).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤cost4 opponent Tamer (the [On Deletion] delete target proving "or Tamers").
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple Lv.5 source (digivolve into Reapermon).
    static PUR5: CardDef = CardDef {
        number: "T-PUR5",
        name: "Pur5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p1 [Main] card that deletes a friendly carrier (drives a real deletion → [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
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
    // A p1 card whose [On Play] digivolves a field Digimon from trash (an EFFECT digivolve).
    static OPP_DIGIVOLVER: CardDef = CardDef {
        number: "T-ODV",
        name: "OppDigivolvermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    // Digivolve p1's field Opp3 (iid 10) into the trash Opp4 for free (an effect digivolve).
                    let p = ctx.controller;
                    if ctx.game.trash(p).is_empty() {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EffectDigivolveFromTrash {
                            target: ctx.game.test_reference(10),
                            trash_index: 0,
                            payment: Payment::WithoutPaying,
                            controller: 1,
                            requirements: RequirementMode::test_ignore_all(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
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

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn dual_lines_collision_blocker_ghost() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert!(
            CARD.properties.contains(&Property::Collision),
            "＜Collision＞ printed icon"
        );
        assert!(
            CARD.properties.contains(&Property::Blocker),
            "＜Blocker＞ printed icon"
        );
        assert!(
            CARD.rule_traits.contains(&"ゴースト型"),
            "[Ghost] (Rule) Trait"
        );
    }

    // [All Turns][OPT]: an effect digivolves the opponent's Digimon → ＜De-Digivolve 1＞ an opponent
    // Digimon (a 2-card opponent stack loses its top).
    #[test]
    fn opp_effect_digivolve_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4, &OPP_DIGIVOLVER, &PUR5]);
        let mut g = base();
        g.turn = 1; // p1's turn — p1 plays a card whose effect digivolves their own Digimon
        g.turn_count = 9;
        g.memory = -10; // p1 can pay the real OnPlay driver's cost.
        // p0's Reapermon on the field (its [All Turns] observer is live).
        g.players[0].battle.push(inst(1, &["T-PUR5", "BT20-078"]));
        // p1's field Opp3 (the digivolve target of OPP_DIGIVOLVER's effect → Opp4).
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].hand = vec!["T-ODV".into()];
        g.players[1].trash = vec!["T-O4".into()]; // the trash card that digivolves onto iid 10
        g.players[1].deck = vec!["T-O3".into(); 3];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::PlayFromHand { player: 1, idx: 0 })
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        let mut dedigi_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    dedigi_offered = true;
                    e.answer_choice(Answer::Iids(vec![10])) // de-digivolve the opponent's now-digivolved Digimon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, -6, "p1 really played the cost-4 driver");
        assert!(
            dedigi_offered,
            "the [All Turns] ＜De-Digivolve 1＞ fired on the effect-digivolve"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives de-dig");
        assert_eq!(
            opp.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed the just-added digivolution card"
        );
    }

    // [On Deletion]: when Reapermon is deleted, delete 1 opponent ≤cost4 Digimon OR Tamer.
    #[test]
    fn on_deletion_deletes_opp_le4_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_TAMER, &OPP4, &DELETER, &PUR5]);
        let mut g = base();
        g.turn = 1; // p1's turn — p1's effect deletes p0's Reapermon
        g.turn_count = 9;
        g.players[0].battle.push(inst(1, &["T-PUR5", "BT20-078"])); // Reapermon on top
        g.players[1].battle.push(inst(10, &["T-OT"])); // a ≤cost4 opponent Tamer
        g.players[1].battle.push(inst(20, &["T-DEL"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the deleter targets Reapermon
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // [On Deletion] deletes the ≤cost4 Tamer
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤cost4 opponent Tamer was deleted"
        );
    }
}
