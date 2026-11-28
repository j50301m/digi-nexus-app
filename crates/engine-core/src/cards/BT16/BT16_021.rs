//! BT16-021 Togemogumon（トゲモグモン） — Digimon / Blue,Green / Lv.4 / DP 5000 / play 5 /
//!   digivolve Blue,Green 3 from Lv.3 (cost 3) / Armor Form / Free / [Mammal].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Wormmon]: Cost 2
//!   ＜Blocker＞＜Armor Purge＞
//!   [All Turns] [Once Per Turn] When an opponent's Digimon becomes suspended, trash the top
//!     digivolution card of 1 of their Digimon. Then, 1 of their Digimon with no digivolution cards
//!     can't attack or block until the end of their turn.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_021::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt16_021::TRASH_DV_PICK;

fn on_opp_suspended(ctx: &Ctx) -> RunResult {
    // "When an OPPONENT's Digimon becomes suspended" — scope via the event's owner.
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    // "trash the top digivolution card of 1 of THEIR Digimon" — Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let trash_cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(trash_cands, 1, 1, &TRASH_DV_PICK)?
        .into_iter()
        .next()
    else {
        // Nothing to trash: the "then" is judged on the board as it stands.
        return then_restrict(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDigivolution {
            iid: target,
            count: 1,
        }],
        // §15-1-6: the "then" reads the POST-trash board, so a Digimon whose last digivolution card
        // just went qualifies; one whose trash was blocked still has it and does not.
        |ctx, _applied| then_restrict(ctx),
    ))
}

/// "Then, 1 of their Digimon with no digivolution cards can't attack or block until the end of their
/// turn." No "may" — a forced pick (§15-1-5), skipped only when nothing qualifies.
fn then_restrict(ctx: &Ctx) -> RunResult {
    let no_dv_cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(no_dv_cands, 1, 1, &RESTRICT_PICK)?
            .into_iter()
            .next()
        {
            Some(target) => {
                let dur = until_their_turn_end(ctx);
                Outcome::Sequence(vec![
                    Op::Restrict {
                        iid: target.clone(),
                        restriction: Restriction::Attack,
                        duration: dur.clone(),
                    },
                    Op::Restrict {
                        iid: target,
                        restriction: Restriction::Block,
                        duration: dur,
                    },
                ])
            }
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT16-021",
    name: "トゲモグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Wormmon]: Cost 2 (exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ワームモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    properties: &[Property::Blocker, Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When an opponent's Digimon becomes suspended, trash the top digivolution card of 1 of their Digimon. Then, 1 of their Digimon with no digivolution cards can't attack or block until the end of their turn.",
            "【お互いのターン】[ターンに1回]相手のデジモンがレストしたとき、相手のデジモン1体の進化元を上から1枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン1体はアタックとブロックができない。",
            "【雙方回合】［每回合1次］對方的數碼寶貝休息時，從最上面廢除對方1隻數碼寶貝的進化元卡1張。之後，在對方回合結束前，對方1隻未持有進化元的數碼寶貝無法攻擊和格擋。",
            "【双方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，丢弃对方1只数码宝贝最上方的1张进化源。此后，直到对方的回合结束为止，对方1只没有进化源的数码宝贝无法进行攻击和阻挡。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_opp_suspended(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A p0 [Main] effect that suspends a chosen Digimon (drives the broadcast trigger).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BARE: CardDef = CardDef {
        number: "T-OBARE",
        name: "OppBare",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: when an opponent's Digimon is suspended (here by p0's effect), trash its top
    // digivolution card, then a no-digivolution opponent Digimon can't attack or block.
    #[test]
    fn on_opp_suspended_trashes_and_restricts() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &OPP_TOP, &OPP_UNDER, &OPP_BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-021"], false)); // Togemogumon
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // the suspender
        g.players[1]
            .battle
            .push(inst(20, &["T-OUND", "T-OTOP"], false)); // opp w/1 digivolution card
        g.players[1].battle.push(inst(21, &["T-OBARE"], false)); // opp w/no digivolution cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        let mut trash_target_picked = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Susmon's "suspend any" → suspend the opponent (iid 20).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&20) && options.contains(&1) =>
                {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Togemogumon: trash the top digivolution card of iid 20 (the bare 21 is offered
                // too, Q2007).
                DecisionKind::ChooseDigimon { options, .. }
                    if !trash_target_picked && options.contains(&20) =>
                {
                    trash_target_picked = true;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Togemogumon: restrict a no-digivolution opponent (iid 21; iid 20 now also qualifies).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![21])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp20 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp 20");
        assert!(
            !opp20.stack().iter().any(|x| x == "T-OUND"),
            "the top digivolution card was trashed"
        );
        let opp21 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 21)
            .expect("opp 21");
        assert!(
            opp21
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Attack)))
                && opp21
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Block))),
            "the no-digivolution opponent can't attack or block"
        );
    }

    // §15-1-6: the "Then" reads the board AFTER the trash, so a Digimon whose only digivolution
    // card just went now has none and must be offered to the restrict pick.
    #[test]
    fn the_just_emptied_digimon_is_offered_to_the_then_pick() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-021"], false));
        g.players[0].battle.push(inst(2, &["T-SUS"], false));
        // The ONLY opponent Digimon, and it has exactly 1 digivolution card: before the trash
        // nothing qualifies for the "no digivolution cards" pick, after it this one does.
        g.players[1]
            .battle
            .push(inst(20, &["T-OUND", "T-OTOP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .cloned()
            .expect("opp 20");
        assert!(
            !opp.stack().iter().any(|x| x == "T-OUND"),
            "the top digivolution card was trashed"
        );
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Attack)))
                && opp
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Block))),
            "the Digimon the trash just emptied can't attack or block"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("ワームモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 2);
    }
}
