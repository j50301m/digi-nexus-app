//! BT12-029 UlforceVeedramon (X Antibody)（アルフォースブイドラモンX抗体） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega,
//!          [Holy Warrior]/[Royal Knight]/[X Antibody], Vaccine.
//! Digivolve: Blue Lv.5: Cost 4.
//! Special Digivolution Condition: [Digivolve] 1 from [UlforceVeedramon]
//! Effect: [When Digivolving] Unsuspend this Digimon or 1 of your blue Tamers.
//!         [All Turns][Once Per Turn] When this Digimon becomes unsuspended, if you have a blue Tamer
//!         in play or this Digimon has [UlforceVeedramon] in its digivolution cards, return 1 of your
//!         opponent's Digimon with the lowest level to its owner's hand.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_029::RETURN_PICK;
use crate::decision::prompt::catalog::bt12_029::UNSUSPEND_PICK;

/// The controller's field blue Tamers (battle-area instances whose top is a blue Tamer).
fn blue_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Blue))
        })
        .map(|i| i.iid())
        .collect()
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut options = vec![me.clone()];
    options.extend(blue_tamers(ctx));
    let chosen = if options.len() == 1 {
        me
    } else {
        match ctx
            .pick_from_iids_prompt(options, 1, 1, &UNSUSPEND_PICK)?
            .first()
        {
            Some(iid) => iid.clone(),
            None => return Ok(Outcome::Nothing),
        }
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: chosen }]))
}

fn on_unsuspend_return_lowest(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "When THIS Digimon becomes unsuspended"
    }
    // "if you have a blue Tamer in play OR this Digimon has [UlforceVeedramon] in its dv-cards".
    let cond = !blue_tamers(ctx).is_empty()
        || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt12_029::NAME_EXACT_1);
    if !cond {
        return Ok(Outcome::Nothing);
    }
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // levelled opponent Digimon only (a §17 0-DP top with no level is excluded from "lowest level").
    let min_lv = CardNumber::lowest(opps.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));
    if !min_lv.exists() {
        return Ok(Outcome::Nothing);
    }
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                == min_lv
        })
        .collect();
    let target = if ties.len() == 1 {
        ties.first().cloned()
    } else {
        ctx.pick_from_iids_prompt(ties, 1, 1, &RETURN_PICK)?
            .first()
            .cloned()
    };
    match target {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT12-029",
    name: "アルフォースブイドラモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 1,
            name_exact: Some("アルフォースブイドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Unsuspend this Digimon or 1 of your blue Tamers.",
                "【進化時】このデジモンか青の自分のテイマー1体をアクティブにする。",
                "【進化時】此數碼寶貝或我方1隻藍色馴獸師置為活動狀態。",
                "【进化时】将此数码宝贝或我方的1张蓝色驯兽师转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon becomes unsuspended, if you have a blue Tamer in play or this Digimon has [UlforceVeedramon] in its digivolution cards, return 1 of your opponent’s Digimon with the lowest level to its owner’s hand.",
                "【お互いのターン】[ターンに1回]このデジモンがアクティブになったとき、青の自分のテイマーがいるかこのデジモンの進化元に「アルフォースブイドラモン」があるなら、最もLv.の低い相手のデジモン1体を手札に戻す。",
                "【雙方回合】［每回合1次］此數碼寶貝為活動狀態時，若場上存在我方藍色馴獸師或此數碼寶貝的進化元中有「究極V龍獸」，將對方1隻Lv.最低的數碼寶貝放回手牌。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为活跃状态时，若我方场上存在蓝色驯兽师或此数码宝贝的进化源中存在“究极V龙兽”，则将对方1只Lv.最低的数码宝贝放回到其手牌中。",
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
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_unsuspend_return_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ULFORCE: CardDef = CardDef {
        number: "T-ULF",
        name: "アルフォースブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] unsuspends self → the [All Turns] box then (a blue Tamer in play) returns the
    // lowest-level opponent Digimon to hand.
    #[test]
    fn digivolving_unsuspends_self_and_returns_lowest() {
        let reg = Registry::new(vec![&CARD, &ULFORCE, &BLUE_TAMER, &FOE3, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Source: a suspended UlforceVeedramon (the unsuspend is observable).
        g.players[0].battle.push(inst(1, &["T-ULF"], true));
        g.players[0].battle.push(inst(2, &["T-BT"], false)); // a blue Tamer → satisfies the condition
        g.players[0].hand = vec!["BT12-029".into()];
        g.players[0].deck = vec!["T-ULF".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // Lv.3 = lowest
        g.players[1].battle.push(inst(11, &["T-F6"], false)); // Lv.6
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // pick the cheaper line
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // unsuspend self
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // return Lv.3
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-level (Lv.3) returned"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-F3".to_string()),
            "returned to owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.6 untouched"
        );
    }

    // [When Digivolving] with NO blue Tamer in play AND NO [UlforceVeedramon] dv-card: the unsuspend
    // box gate fails → no opponent Digimon is returned.
    // The condition's SECOND half on its own: no blue Tamer anywhere, the gate is satisfied purely
    // by an [UlforceVeedramon]-NAMED digivolution card. Without this the whole
    // `name_in_under_cards` branch is dead in tests — both sibling cases here are carried by the
    // blue-Tamer half, so stubbing the name read to `false` left them green.
    #[test]
    fn under_card_name_alone_satisfies_the_return_condition() {
        let reg = Registry::new(vec![&CARD, &ULFORCE, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Suspended blue Lv.5 NAMED [UlforceVeedramon] — after digivolving it becomes an under-card,
        // which is what the name read must see. No blue Tamer is in play.
        g.players[0].battle.push(inst(1, &["T-ULF"], true));
        g.players[0].hand = vec!["BT12-029".into()];
        g.players[0].deck = vec!["T-ULF".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false));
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
                // The [UlforceVeedramon] source matches BOTH the printed Blue-Lv.5 line and the
                // special `1 from [UlforceVeedramon]` line, so a line pick is raised here (the
                // sibling tests use a plain-named source and never see it).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "an [UlforceVeedramon] under-card alone satisfies the gate → lowest-level foe returned"
        );
    }

    #[test]
    fn no_return_without_condition() {
        // A NON-named, NON-blue-Tamer source so neither gate is met after digivolve.
        static PLAIN5: CardDef = CardDef {
            number: "T-P5",
            name: "Plain5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN5, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Suspended plain-named blue Lv.5 source (no blue Tamer, no [UlforceVeedramon] under-card).
        g.players[0].battle.push(inst(1, &["T-P5"], true));
        g.players[0].hand = vec!["BT12-029".into()];
        g.players[0].deck = vec!["T-P5".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false));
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
                // [When Digivolving] unsuspend pick: self (iid 1) — fires the WhenUnsuspended box.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // The condition (blue Tamer OR [UlforceVeedramon] under-card) is unmet → Lv.3 foe NOT returned.
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no condition met → opponent Digimon not returned"
        );
    }

    // Regression: "a blue Tamer in play" is the Tamer's CURRENT colour. With a plain
    // (non-[UlforceVeedramon]) source, a printed-red Tamer an effect made blue (§2-2 gained colour,
    // Q1728) alone satisfies the gate — the lowest-level foe is returned. (The printed read
    // answered "red" and returned nothing.)
    #[test]
    fn a_tamer_that_is_blue_only_by_effect_satisfies_the_return_condition() {
        static PLAIN5: CardDef = CardDef {
            number: "T-P5",
            name: "Plain5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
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
        let reg = Registry::new(vec![&CARD, &PLAIN5, &RED_TAMER, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P5"], true));
        let mut tamer = inst(2, &["T-RT"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT12-029".into()];
        g.players[0].deck = vec!["T-P5".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false));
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
                // [When Digivolving] pick: self (iid 1) — the recoloured Tamer is ALSO offered here,
                // which is the same site read; unsuspend self to fire the return box.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer is blue NOW ⇒ the gate is met ⇒ the Lv.3 foe was returned"
        );
    }
}
