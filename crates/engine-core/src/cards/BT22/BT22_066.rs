//! BT22-066 Raidenmon ACE（ライデンモンACE） — Digimon / Black·Green / Lv.6 / DP 12000 / play 7 / Mega / Virus /
//!   [Machine][DM][Ver.5].
//! Digivolve: Black·Green Lv.5: Cost 4 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.5 w/[DM] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞
//!   ＜Collision＞ ＜Blocker＞
//!   [On Play] [When Digivolving] You may unsuspend 1 Digimon. Then, you may suspend 1 Digimon.
//!   [All Turns] [Once Per Turn] When any of your [Ver.5] trait Digimon suspend, ＜De-Digivolve 1＞ 1 of
//!     your opponent's Digimon.
//!   [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4924 — the `[On Play][When Digivolving]` unsuspend/suspend can each target EITHER your or your
//!   opponent's Digimon.
//!
//! - properties: ＜Blast Digivolve＞ (§16-26) + ＜Collision＞ (§16-30) + ＜Blocker＞ (§12-1) + ＜Overflow (-4)＞
//!   (§4-19 ACE, from the JP `[特別ルール] ≪オーバーフロー《-4》≫`; the EN dump omits the icon).
//!
//! References: §15-1-2, §15-10-2-1, §15-8-3-7.

use crate::card_query::catalog::bt22_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_066::DEDIG_PICK;
use crate::decision::prompt::catalog::bt22_066::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt22_066::UNSUSPEND_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT22-066");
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

/// effect[1]/[2] `[On Play]`/`[When Digivolving]`: OPTIONAL unsuspend 1 Digimon, then OPTIONAL suspend 1.
fn unsuspend_then_suspend(ctx: &Ctx) -> RunResult {
    // §1-3-3: either orientation is legal for each independent optional choice.
    let unsusp = ctx.all_digimons(Filter::any_digimon());
    if unsusp.is_empty() {
        return may_suspend_one(ctx);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(unsusp, 0, 1, &UNSUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return may_suspend_one(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid }],
        |ctx, _applied| may_suspend_one(ctx),
    ))
}

/// "Then, you may suspend 1 Digimon." §1-3-3 / §15-8-3-7.
fn may_suspend_one(ctx: &Ctx) -> RunResult {
    let susp = ctx.all_digimons(Filter::any_digimon());
    if susp.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(susp, 0, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

/// effect[3] `[All Turns][OPT]` `When::WhenSuspended`: when one of your [Ver.5] Digimon suspends,
/// ＜De-Digivolve 1＞ 1 opponent Digimon.
fn on_ver5_suspend_dedigivolve(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_digimon
            && m.facts.matches_trait(&query::TRAIT_EXACT_1)
    }) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid: t, max: 1 }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT22-066",
    name: "ライデンモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DM] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name.
    also_named: &["ライデンモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Overflow(4),
        Property::Collision,
        Property::Blocker,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる)",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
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
                "[On Play] [When Digivolving] You may unsuspend 1 Digimon. Then, you may suspend 1 Digimon.",
                "【登場時】【進化時】デジモン1体をアクティブにできる。その後、デジモン1体をレストできる。",
                "【登場時】【進化時】1隻數碼寶貝可置為活動狀態。之後，1隻數碼寶貝可以休息。",
                "【登场时】【进化时】可以将1只数码宝贝转换为活跃状态。此后，可以将1只数码宝贝转换为休息状态。",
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
                "[All Turns] [Once Per Turn] When any of your [Ver.5] trait Digimon suspend, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]特徴に「Ver.5」を持つ自分のデジモンがレストしたとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］我方擁有「Ver.5」特徵的數碼寶貝休息時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当我方拥有“Ver.5”特征的数码宝贝转换为休息状态时，将对方的1只数码宝贝《退化1》。",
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
                run: |ctx| unsuspend_then_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_then_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_ver5_suspend_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Red (NOT black/green) Lv.5 [DM] → matches ONLY the [DM] special line (cost 3), so the digivolve
    // has a single line and raises no §8-1-2-1 cost-mode choice.
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A your-side [Ver.5] Digimon (its suspend triggers effect[3]).
    static VER5: CardDef = CardDef {
        number: "T-V5",
        name: "Ver5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VER_5],
        ..CardDef::EMPTY
    };
    static FOE_LO: CardDef = CardDef {
        number: "T-FLO",
        name: "FoeLomon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_HI: CardDef = CardDef {
        number: "T-FHI",
        name: "FoeHimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_and_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(CARD.properties.contains(&Property::Collision));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(crate::test_name_is(&CARD, "ライデンモン"));
    }

    // {Hand}[Counter] (effect index 0): during the opponent's attack, blast-digivolve from the
    // defending Digimon; the resulting [When Digivolving] unsuspend/suspend is declined both times.
    #[test]
    fn counter_blast_digivolves_from_hand_during_an_attack() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE_LO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FLO"], false)); // p0 attacker
        let mut src = inst(2, &["T-S5"], true); // suspended so it can be attacked
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["BT22-066".into()];
        g.players[1].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // The single hand counter goes straight to its optional source pick (ST15-12 collapse).
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        // Decline every follow-up: the [When Digivolving] halves each ask a gate before a pick.
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "the run finished");
        let c = e.committed();
        let inst = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["T-S5", "BT22-066"],
            "blast-digivolved on the [DM] special line"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "BT22-066"),
            "left the hand"
        );
    }

    // [On Play] (effect index 1): playing Raidenmon ACE unsuspends a suspended ally, then declines
    // the follow-up suspend pick.
    // The "Then, you may suspend 1 Digimon" reads the post-unsuspend board: with only ONE Digimon on
    // the field and it suspended, the suspend window exists only because this effect's own first half
    // unsuspended it. Reverting the two-step split leaves the suspend pool empty.
    #[test]
    fn the_suspend_sees_the_digimon_its_own_unsuspend_freed() {
        let reg = Registry::new(vec![&CARD, &VER5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-066".into()];
        g.players[0].battle.push(inst(1, &["T-V5"], true)); // the only Digimon, suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut suspend_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_suspend = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == SUSPEND_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_suspend {
                        suspend_offered = true;
                        assert!(
                            options.contains(&1),
                            "the just-unsuspended Digimon is a suspend candidate"
                        );
                    }
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            suspend_offered,
            "the Then clause offered a suspend on the post-unsuspend board"
        );
    }

    // Neither half of "You may unsuspend 1 Digimon. Then, you may suspend 1 Digimon." is an
    // activation decision: the `[On Play]` fires whatever the answers are. The first window is the
    // run's first question and the second sits in a `Then` continuation — both must read
    // "carry out this effect?", never "activate this effect?" (§15-1-6, §15-4-1-1/-1-2, Q2620).
    #[test]
    fn neither_you_may_half_is_titled_as_an_activation() {
        let reg = Registry::new(vec![&CARD, &VER5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-V5"], true));
        g.players[0].hand = vec!["BT22-066".into()];
        let mut e = Engine::new(g, &reg);
        let mut yesno_intents: Vec<PickIntent> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2]), Answer::Iids(vec![])],
            |d| {
                if matches!(d.kind, DecisionKind::ChooseDigimon { min: 0, .. }) {
                    yesno_intents.push(d.prompt.intent);
                }
            },
        );
        assert_eq!(
            yesno_intents,
            vec![PickIntent::Choose, PickIntent::Choose],
            "both optional picks use the choice intent"
        );
    }

    #[test]
    fn on_play_unsuspends_suspended_ally() {
        let reg = Registry::new(vec![&CARD, &VER5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-V5"], true)); // suspended ally to unsuspend
        g.players[0].hand = vec!["BT22-066".into()];
        let mut e = Engine::new(g, &reg);
        // Each independent optional processing is accepted by choosing its target.
        let mut kinds: Vec<DecisionKind> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2]), Answer::Iids(vec![])],
            |d| kinds.push(d.kind.selection_kind().clone()),
        );
        assert_eq!(kinds.len(), 2);
        assert!(
            kinds
                .iter()
                .all(|kind| matches!(kind, DecisionKind::ChooseDigimon { min: 0, max: 1, .. }))
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the ally was unsuspended by [On Play]"
        );
    }

    // [When Digivolving]: unsuspend your suspended [Ver.5] ally (→ its suspend? no, unsuspend), then
    // suspend it back — the suspend triggers effect[3] ＜De-Digivolve 1＞ on an opponent.
    #[test]
    fn unsuspend_then_suspend_ver5_triggers_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &SRC5, &VER5, &FOE_LO, &FOE_HI, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // digivolve source → Raidenmon
        g.players[0].battle.push(inst(2, &["T-V5"], false)); // your unsuspended [Ver.5] ally
        g.players[0].hand = vec!["BT22-066".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1]
            .battle
            .push(inst(10, &["T-FLO", "T-FHI"], false)); // Lv.5 over Lv.4 → De-Digivolve target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // unsuspend pick: nothing suspended → skip (empty). suspend pick: choose the Ver.5 ally (2).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                // ＜De-Digivolve＞ pick → the opponent Lv.5.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the Ver.5 ally was suspended by the [On Play] clause"
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe on field");
        assert_eq!(
            foe.stack(),
            vec!["T-FLO"],
            "the Ver.5 suspend triggered ＜De-Digivolve 1＞ on the opponent"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_both_optional_halves_keep_both_orientations()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (unsuspend, suspend) in [(Some(2), Some(11)), (Some(3), Some(10)), (None, None)] {
            // Trusted snapshot: ordinary Digimon on each side; neither selected ally has Ver.5.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(2, &["ST1-03"], false),
                state_instance(3, &["ST1-03"], true),
            ];
            game.players[1].battle = vec![
                state_instance(10, &["ST1-03"], false),
                state_instance(11, &["ST1-03"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("unsuspend choice")?;
            assert_eq!(d.prompt.label.as_ref(), Some(&*UNSUSPEND_PICK));
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = d.kind.selection_kind()
            else {
                return Err("any unsuspend selection".into());
            };
            assert_eq!(options, &vec![2, 3, 30, 10, 11]);
            assert_eq!((*min, *max), (0, 1));
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    Answer::Iids(unsuspend.into_iter().collect())
                )?,
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("independent suspend choice")?;
            assert_eq!(d.prompt.label.as_ref(), Some(&*SUSPEND_PICK));
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = d.kind.selection_kind()
            else {
                return Err("any suspend selection".into());
            };
            assert_eq!(options, &vec![2, 3, 30, 10, 11]);
            assert_eq!((*min, *max), (0, 1));
            assert_eq!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(unsuspend != Some(3))
            );
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    Answer::Iids(suspend.into_iter().collect())
                )?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().memory,
                3,
                "ten minus the printed seven play cost"
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(false)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(unsuspend != Some(3))
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .map(|i| i.suspended),
                Some(suspend == Some(10))
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 11)
                    .map(|i| i.suspended),
                Some(true)
            );
        }
        Ok(())
    }
}
