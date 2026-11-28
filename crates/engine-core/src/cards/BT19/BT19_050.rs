//! BT19-050 Rapidmon ACE（ラピッドモンACE） — Green Digimon / Lv.5 / DP 8000 / play 5 / digivolve Green 3 from Lv.4 /
//!   Ultimate / Vaccine / [Cyborg].
//! Effect: {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without
//!           paying the cost.)
//!         [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of
//!           their Digimon or Tamers can't unsuspend until the end of their turn.
//!         [Special Rule] ＜Overflow (-3)＞ (As this card moves from the field or under a card to an
//!           area other than those, lose 3 memory.)
//! Inherited: [Your Turn] This Digimon gets +4000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_050::RESTRICT_PROMPT;
use crate::decision::prompt::catalog::bt19_050::SUSPEND_PROMPT;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT19-050");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining the sole hand counter
    // declines it (ST15-12).
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// The opponent's battle-area "Digimon or Tamer" instances (field Digimon incl. egg §4-3-1, or a
/// Tamer) — the targeting set the AND-only `Filter` can't express.
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon/Tamer, then restrict 1 (independently
/// chosen) from unsuspending until the end of their turn.
fn suspend_then_restrict(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return restrict_opponent(ctx);
    }
    let ops = Simultaneous::Suspend {
        targets: ctx.pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PROMPT)?,
    }
    .into_ops();
    if ops.is_empty() {
        return restrict_opponent(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| restrict_opponent(ctx)))
}

fn restrict_opponent(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let targets = ctx.pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PROMPT)?;
    Ok(ops_or_nothing(
        Simultaneous::Restrict {
            targets,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-050",
    name: "ラピッドモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name.
    also_named: &["ラピッドモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until the end of their turn.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_restrict(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(4000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPTAMER: CardDef = CardDef {
        number: "T-OTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended(g: &Game, iid: crate::Iid) -> bool {
        g.players
            .iter()
            .flat_map(|p| p.battle.iter())
            .find(|i| i.iid == iid)
            .map(|i| i.suspended)
            .unwrap_or(false)
    }

    // [When Digivolving]: suspend an opponent Digimon, then restrict a Tamer from unsuspending.
    #[test]
    fn digivolving_suspends_and_restricts() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP, &OPPTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // green Lv.4 source
        g.players[0].hand = vec!["BT19-050".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OTMR"])); // a Tamer is a valid target too
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picked_suspend = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if !picked_suspend => {
                    picked_suspend = true;
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the Digimon
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        suspended(e.game(), 10),
                        "the first step has already resolved"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(suspended(c, 10), "the opponent Digimon was suspended");
        let mods = crate::collect_modifiers(c, &reg, 11);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opponent Tamer can't unsuspend until the end of their turn"
        );
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: a legal Lv.4 source blast-digivolves into Rapidmon
    // ACE for free, during an opponent's attack.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // a Lv.4 green blast source
        g.players[0].hand = vec!["BT19-050".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The [When Digivolving] suspend-then-restrict follow-up (fired by the blast itself):
                // target the opponent's attacking Digimon (iid 10).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT19-050"),
            "blast-digivolved into Rapidmon ACE"
        );
    }

    // effect[1] [On Play]: same suspend-then-restrict body, driven by a direct hand play.
    #[test]
    fn on_play_suspends_and_restricts() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPPTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-050".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OTMR"])); // a Tamer is a valid target too
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picked_suspend = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if !picked_suspend => {
                    picked_suspend = true;
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the Digimon
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        suspended(e.game(), 10),
                        "the first step has already resolved"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            suspended(c, 10),
            "the opponent Digimon was suspended by [On Play]"
        );
        let mods = crate::collect_modifiers(c, &reg, 11);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opponent Tamer can't unsuspend until the end of their turn"
        );
    }

    // ACE name alias + icons + inherited [Your Turn] +4000 DP.
    #[test]
    fn icons_alias_and_inherited_plus_4000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        assert!(crate::test_name_is(&CARD, "ラピッドモン"), "§2-3-1-4 alias");
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        // Buried Rapidmon ACE under a host (stack is bottom→top: BT19-050 under, host on top) → its
        // [Your Turn] inherited +4000 DP rides up to the host top.
        g.players[0].battle.push(inst(1, &["BT19-050", "T-HOST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 15000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            15000,
            "11000 + 4000 (inherited, your turn)"
        );
    }
}
