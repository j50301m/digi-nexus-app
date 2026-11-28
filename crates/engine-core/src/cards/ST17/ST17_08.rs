//! ST17-08 MegaGargomon ACE（セントガルゴモンACE） — Green/Black Digimon, Lv.6, DP 12000, play cost 7, Mega, [Machine],
//! Vaccine.
//! Digivolve: Green Lv.5: Cost 4 / Black Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve][Rapidmon] in name: Cost 5
//!         [Hand][Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.) ＜Blocker＞ ＜Reboot＞
//!         [When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Then, 2 of their
//!           Digimon or Tamers can't unsuspend or digivolve until the end of their turn.
//!         [When Digivolving][End of Attack][Once Per Turn] You may unsuspend this Digimon.
//!         [Special Rule] ＜Overflow (-4)＞
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed Green-Lv.5 + Black-Lv.5 (cost 4), plus the special `[Rapidmon] in name`
//!   line (cost 5, level-agnostic — covers the Lv.4 Rapidmon ST17-06, which the printed Lv.5 lines
//!   miss; the higher cost is faithful — it relaxes the level).
//!
//! - properties: ＜Blocker＞ ＜Reboot＞ ＜Blast Digivolve＞ (§16-26) ＜Overflow(4)＞ (§4-19 ACE).
//!
//! - effect[1] `[When Digivolving]`: suspend 2 of the opponent's Digimon-or-Tamers (A-targeting via
//!   a hand-built iid list — "Digimon or Tamer" is a card-type OR the `Filter` can't express); then
//!   restrict 2 of them from unsuspending (A3) AND digivolving (A4) until the end of their turn.
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

// Card-specific decision prompts: this card targets "Digimon OR Tamers", which the generic
// `Purpose` verbs ("…a target") can't convey — so author the precise 4-language text right here.
use crate::decision::prompt::catalog::st17_08::RESTRICT_PROMPT;
use crate::decision::prompt::catalog::st17_08::SUSPEND_PROMPT;
use crate::decision::prompt::catalog::st17_08::UNSUSPEND_SELF_PROMPT;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("ST17-08");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining = decline the counter
    // (see ST15-12 / the single-counter collapse in `Sim::attack`).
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
    ctx.game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

fn when_digivolving_suspend(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    let chosen = ctx.pick_from_iids_prompt(cands, 2, 2, &SUSPEND_PROMPT)?;
    let ops: Vec<Op> = Simultaneous::Suspend { targets: chosen }.into_ops();
    if ops.is_empty() {
        return restrict_after_suspend(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        restrict_after_suspend(ctx)
    }))
}

fn restrict_after_suspend(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    let to_restrict = ctx.pick_from_iids_prompt(cands, 2, 2, &RESTRICT_PROMPT)?;
    let dur = until_their_turn_end(ctx);
    let mut ops = Vec::new();
    {
        let batch_targets = to_restrict;
        ops.extend(
            Simultaneous::Restrict {
                targets: batch_targets.clone(),
                restriction: Restriction::Unsuspend,
                duration: dur.clone(),
            }
            .into_ops(),
        );
        ops.extend(
            Simultaneous::Restrict {
                targets: batch_targets.clone(),
                restriction: Restriction::Digivolve,
                duration: dur,
            }
            .into_ops(),
        );
    }
    Ok(Outcome::Sequence(ops))
}

fn may_unsuspend_self(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_SELF_PROMPT)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-08",
    name: "セントガルゴモンACE",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: Some("ラピッドモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    // §2-3-1-4: "ACE" is a name suffix, not part of the name — also match "MegaGargomon".
    also_named: &["セントガルゴモン"],
    properties: &[
        Property::Blocker,
        Property::Reboot,
        Property::BlastDigivolve,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Then, 2 of their Digimon or Tamers can't unsuspend or digivolve until the end of their turn.",
                "【進化時】相手のデジモン/テイマー2体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならず、進化できない。",
                "【進化時】使對方2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態，無法進化。",
                "【进化时】将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态，无法进化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Attack] [Once Per Turn]",
                "【進化時】【アタック終了時】［ターンに1回］",
                "【進化時】【攻擊結束時】［每回合1次］",
                "【进化时】【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Attack] [Once Per Turn] You may unsuspend this Digimon.",
                "【進化時】【アタック終了時】［ターンに1回］このデジモンをアクティブにできる。",
                "【進化時】【攻擊結束時】［每回合1次］此數碼寶貝可置為活動狀態。",
                "【进化时】【攻击结束时】[每回合1次]可以将此数码宝贝转换为活跃状态。",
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
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_suspend(ctx),
            },
        ),
        // ONE combined box — the printed [Once Per Turn] spans both timings.
        Effect::new(
            When::WhenDigivolvingOrEndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| may_unsuspend_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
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

    #[test]
    fn when_digivolving_suspends_and_restricts_two() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP, &OPPTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].battle.push(stack_of(1, &["T-SRC5"])); // black Lv.5 source (single cost-4 line)
        g.players[0].hand = vec!["ST17-08".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(2, &["T-OPP"]));
        g.players[1].battle.push(stack_of(3, &["T-OTMR"])); // a Tamer counts as a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picked_suspend = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } if !picked_suspend => {
                    picked_suspend = true;
                    e.answer_choice(Answer::Iids(vec![2, 3]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(suspended(e.game(), 2) && suspended(e.game(), 3));
                    e.answer_choice(Answer::Iids(vec![2, 3]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the [When Digivolving] unsuspend-self
            };
        }
        assert!(suspended(e.committed(), 2) && suspended(e.committed(), 3));
        for iid in [2, 3] {
            let mods = crate::collect_modifiers(e.committed(), &reg, iid);
            assert!(mods.contains(&Modifier::Restrict(Restriction::Unsuspend)));
            assert!(mods.contains(&Modifier::Restrict(Restriction::Digivolve)));
        }
    }

    // box #2 [When Digivolving][OPT] "you may unsuspend this Digimon" (real drive): the source is
    // SUSPENDED before the digivolve (§8 keeps the state), so ACCEPTING the gate is observable.
    #[test]
    fn when_digivolving_may_unsuspend_self() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        let mut src = stack_of(1, &["T-SRC5"]); // black Lv.5 source (single cost-4 line)
        src.suspended = true;
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["ST17-08".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // ACCEPT the unsuspend-self gate
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST17-08"),
            "the digivolve landed"
        );
        assert!(
            !suspended(c, 1),
            "[When Digivolving] unsuspended the (previously suspended) Digimon"
        );
    }

    // box #0 {Hand}[Counter] ＜Blast Digivolve＞ (real drive): the counter window actually TAKES the
    // blast, so the hand card lands on the source for free. (The prompt-only test below never
    // resumes, so it leaves the box without a single op.)
    #[test]
    fn blast_counter_digivolves_the_source_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // p0 is the attacker; the counter window belongs to p1
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["T-OPP"])); // p0 attacker
        g.players[1].battle.push(stack_of(2, &["T-SRC5"])); // p1 black-Lv.5 Blast source
        g.players[1].hand = vec!["ST17-08".into()];
        g.players[1].deck = vec!["T-OPP".into()]; // §8-1-3 draw on the blast digivolution
        g.players[1].security = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST17-08"),
            "＜Blast Digivolve＞ stacked the hand card onto the source"
        );
        assert_eq!(c.memory, 3, "＜Blast Digivolve＞ pays no cost");
    }

    #[test]
    fn restriction_digivolve_excludes_a_blast_digivolve_source() {
        // A4×A3 regression (the recurring "擴張既有路徑沒重套規則" class): a source restricted from
        // digivolving must NOT be a ＜Blast Digivolve＞ source either (§16-26 waives only the cost).
        // Revert the `Restriction::Digivolve` filter in `blast_digivolve_sources` → this fails.
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["T-SRC5"])); // a legal black-Lv.5 blast source
        assert!(
            crate::sim::blast_digivolve_sources(crate::Board::full(&g, g.turn), &reg, 0, "ST17-08")
                .contains(&1),
            "unrestricted → a valid Blast source"
        );
        g.players[0].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        assert!(
            !crate::sim::blast_digivolve_sources(
                crate::Board::full(&g, g.turn),
                &reg,
                0,
                "ST17-08"
            )
            .contains(&1),
            "＜can't digivolve＞ → excluded from Blast sources"
        );
    }

    #[test]
    fn end_of_attack_may_unsuspend_self() {
        // MegaGargomon attacks (suspends), then its [End of Attack] unsuspends it.
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["ST17-08"]));
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-OPP"]);
            i.suspended = true; // a suspended target so the attack is legal
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        // The only decision in this line is the [End of Attack] "may unsuspend" → yes.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !suspended(e.committed(), 1),
            "[End of Attack] unsuspended MegaGargomon"
        );
    }

    // Regression: the printed [Once Per Turn] spans BOTH timings of the ONE combined
    // `[When Digivolving][End of Attack]` box — accepting the unsuspend at the digivolve spends
    // the attack-end use the same turn. Revert to the split two-effect authoring (two OPT keys)
    // → the [End of Attack] half fires again and unsuspends → this fails.
    #[test]
    fn unsuspend_opt_key_spans_digivolve_and_attack_end() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        let mut src = stack_of(1, &["T-SRC5"]); // black Lv.5 source, SUSPENDED pre-digivolve
        src.suspended = true;
        src.entered_turn = 0; // not summoning-sick (turn_count 2) → may attack after unsuspending
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["ST17-08".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 draw
        g.players[1].security = vec!["T-OPP".into(); 2]; // survivable security checks (12000 wins)
        let mut e = Engine::new(g, &reg);
        // Digivolve; ACCEPT the [When Digivolving] unsuspend (burns the box's single OPT key).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // accept the unsuspend gate
            };
        }
        assert!(!suspended(e.committed(), 1), "digivolve-unsuspend landed");
        // Same turn: attack the player. Attacking suspends (§11-2-2); the [End of Attack] half
        // must NOT fire again (the one OPT key is spent) — the driver would answer yes.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // a (buggy) second gate would be accepted
            };
        }
        assert!(
            suspended(e.committed(), 1),
            "one OPT key across both timings: no second unsuspend at [End of Attack]"
        );
    }

    // (bug): a `{Hand}[Counter]` ＜Blast Digivolve＞ reads "digivolve into THIS card", so its
    // source pick must NAME the card being digivolved into — the hand card has no field instance, so
    // `run_effect` names `pe.source` as the off-field display source. Reverting that fix (passing
    // `None`) drops the source and the prompt can't show "this card" → fail.
    #[test]
    fn blast_counter_prompt_names_the_card_to_digivolve_into() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // p0 is the attacker
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["T-OPP"])); // p0 attacker
        g.players[1].battle.push(stack_of(2, &["T-SRC5"])); // p1 black-Lv.5 Blast source
        g.players[1].hand = vec!["ST17-08".into()]; // p1 {Hand}[Counter] ＜Blast Digivolve＞
        g.players[1].deck = vec!["T-OPP".into()]; // §8-1-3 draw on the blast digivolution
        g.players[1].security = vec!["T-OPP".into()]; // a security card so attacking the player is legal
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "counter timing opens its window"
        );
        // §11-3-1: the counter window IS the declaration — take the only offer, then the ＜Blast
        // Digivolve＞ source pick is what names the card.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("decision");
        assert_eq!(
            d.prompt.source.as_deref(),
            Some("ST17-08"),
            "the ＜Blast Digivolve＞ prompt names the card being digivolved into ('this card')"
        );
    }
}
