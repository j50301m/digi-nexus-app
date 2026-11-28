//! EX8-044 HerculesKabuterimon ACE（ヘラクルカブテリモンACE） — Digimon / Green / Lv.6 / DP 11000 / play 6 / Mega / Vaccine /
//!   [Insectoid]/[Nature Spirits].
//! Digivolve (standard): Green Lv.5: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSp] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!     the cost.)
//!   [On Play] [When Digivolving] You may suspend up to 3 Digimon. For each of your opponent's Digimon
//!     this effect suspended, gain 1 memory.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, until the end of your opponent's turn,
//!     1 of your Digimon gains ＜Piercing＞ and gets +3000 DP.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q3930 — you may suspend EITHER player's Digimon; the memory gain counts ONLY the OPPONENT's
//!           Digimon that this effect actually suspended.
//!
//! References: §15-12, §16, §2-3-1-4, §6-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_044::PIERCING_PICK;
use crate::decision::prompt::catalog::ex8_044::SUSPEND_PICK;

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX8-044");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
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

/// `[On Play]`/`[When Digivolving]`: suspend up to 3 Digimon on either side; gain 1
/// memory per OPPONENT Digimon this effect suspended (Q3930).
fn suspend_up_to_three(ctx: &Ctx) -> RunResult {
    // "up to 3" is a label-only mass pick.
    let picks = ctx.pick_digimons_prompt(Filter::any_digimon(), 0, 3, &SUSPEND_PICK)?;
    if picks.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let controller = ctx.controller;
    let opponent_picks: Vec<bool> = picks
        .iter()
        .map(|iid| crate::find_instance(ctx.game, iid).is_some_and(|(p, _)| p == opp))
        .collect();
    let ops: Vec<Op> = Simultaneous::Suspend {
        targets: picks.clone(),
    }
    .into_ops();
    Ok(Outcome::then_sequence(ops, move |_ctx, applied| {
        let count = opponent_picks
            .iter()
            .enumerate()
            .filter(|(i, is_opponent)| {
                **is_opponent && applied.members(0).get(*i).is_some_and(OpReport::took)
            })
            .count();
        Ok(if count == 0 {
            Outcome::Nothing
        } else {
            Outcome::Sequence(vec![Op::GainMemory {
                player: controller,
                delta: count as i32,
            }])
        })
    }))
}

/// `[All Turns][Once Per Turn]`: when THIS Digimon suspends, grant 1 of your Digimon ＜Piercing＞ +
/// +3000 DP until the end of the opponent's turn.
fn on_self_suspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Broadcast `Event::Suspended` — gate to THIS instance's own suspend.
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PIERCING_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Piercing,
            duration: until_their_turn_end(ctx),
        },
        Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-044",
    name: "ヘラクルカブテリモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[NSp] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::NSP],
    also_named: &["ヘラクルカブテリモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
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
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend up to 3 Digimon. For each of your opponent's Digimon this effect suspended, gain 1 memory.",
                "【登場時】【進化時】デジモン3体までをレストできる。この効果でレストした相手のデジモン1体ごとに、メモリー+1。",
                "【登場時】【進化時】至多3隻數碼寶貝可以休息。對方每有1隻以此效果休息的數碼寶貝，記憶體+1。",
                "【登场时】【进化时】可以将最多3只数码宝贝转换为休息状态。对方每有1只数码宝贝因此效果转换为休息状态，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, until the end of your opponent's turn, 1 of your Digimon gains ＜Piercing＞ and gets +3000 DP.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、相手のターン終了まで、自分のデジモン1体は≪貫通≫を得て、DP+3000。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，在對方回合結束前，我方1隻數碼寶貝獲得《貫通》、DP+3000。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，直到对方的回合结束为止，我方的1只数码宝贝获得《贯通》效果，且DP+3000。",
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
                run: |ctx| suspend_up_to_three(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_up_to_three(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_self_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YOURS: CardDef = CardDef {
        number: "T-YOU",
        name: "Yoursmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // A plain green Lv.5 (no [NSp]): the ＜Blast Digivolve＞ source and the normal digivolve base.
    // Plain on purpose — only ONE printed line fits, so the engine never asks which cost to pay.
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &YOURS, &OPP, &GREEN5, &SEC_TAMER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-YOU".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] (Q3930): suspend 1 of your Digimon + 2 opponent Digimon. One opponent's suspension
    // is prohibited, so only the one actual opponent-side transition gains memory.
    #[test]
    fn suspends_and_gains_memory_per_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8; // play cost 6
        g.players[0].battle.push(inst(1, &["T-YOU"], false));
        g.players[0].hand = vec!["EX8-044".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut blocked = inst(11, &["T-OPP"], false);
        blocked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(blocked);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1, 10, 11])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| !i.suspended),
            "the selected but suspend-restricted opponent stays unsuspended"
        );
        assert_eq!(
            c.memory,
            8 - 6 + 1,
            "1 memory for the ONE opponent Digimon suspended"
        );
    }

    // Suspending only your OWN Digimon gains nothing (Q3930).
    #[test]
    fn suspending_only_own_gains_no_memory() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-YOU"], false));
        g.players[0].hand = vec!["EX8-044".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1])],
        );
        assert_eq!(e.committed().memory, 8 - 6, "no opponent Digimon suspended");
    }

    // The same body on the [When Digivolving] side (the plain green Lv.5 line, cost 3).
    #[test]
    fn when_digivolving_suspends_and_gains_memory() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].hand = vec!["EX8-044".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(c.memory, 8 - 3 + 1);
    }

    // [All Turns][OPT]: the [On Play] pick includes HerculesKabuterimon ITSELF, so its own suspend
    // fires the self-suspend box — 1 of your Digimon gains ＜Piercing＞ and +3000 DP.
    #[test]
    fn self_suspend_grants_piercing_and_dp() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-YOU"], false));
        g.players[0].hand = vec!["EX8-044".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                // `next_iid` is 40, so the freshly played HerculesKabuterimon is iid 40.
                Answer::Iids(vec![40]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 40)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "the chosen ally gained ＜Piercing＞"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 4000 + 3000, "and +3000 DP");
    }

    // Suspending someone ELSE does not fire the self-suspend box: the ally gets no ＜Piercing＞ and
    // no question about it is ever raised.
    #[test]
    fn other_suspend_does_not_fire() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-YOU"], false));
        g.players[0].hand = vec!["EX8-044".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(!crate::has_keyword(c, &reg, 1, Property::Piercing));
        assert_eq!(crate::effective_dp(c, &reg, 1), 4000);
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks, this card comes out of the hand
    // onto one of your Digimon for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — the counter window belongs to p0
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].hand = vec!["EX8-044".into()];
        g.players[0].security = vec![SecCard::down("T-STM".into()); 2];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            // The counter window (one per security check), then the resulting [When Digivolving]
            // suspend pick — declined, so the blast itself is what this test measures.
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Iids(vec![]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX8-044"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }
    #[test]
    fn blast_herculeskabuterimon_self_suspend_grants_end_current_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            game.players[owner].battle = vec![witness::instance(1, &["ST4-09"])];
            game.players[owner].hand = vec!["EX8-044".into()];
            game.players[owner].security = vec![SecCard::down("ST1-03".into())];
            game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), 14000);
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Piercing
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                11000,
                "the actual counter and self-suspend grant ends at the current opponent end"
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Piercing
            ));
        }
    }
}
