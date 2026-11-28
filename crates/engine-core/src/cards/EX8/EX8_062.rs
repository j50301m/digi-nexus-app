//! EX8-062 Piedmon ACE（ピエモンACE） — Digimon / Purple・Yellow / Lv.6 / DP 12000 / play 7 / Mega / Virus /
//!   [Wizard]/[Nightmare Soldiers].
//! Digivolve (standard): Purple・Yellow Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSo] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying
//!     the cost.)
//!   [On Play] [When Digivolving] Activate the effect below 4 times:
//!     ・1 of your opponent's Digimon gets -2000 DP for the turn.
//!   [All Turns] [Once Per Turn] When other Digimon are deleted, you may play 1 level 4 or lower [NSo]
//!     trait Digimon card from your trash without paying the cost.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q3948, Q3949, Q3950, §17, §2-3-1-4, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_062::MINUS_2000_1;
use crate::decision::prompt::catalog::ex8_062::MINUS_2000_2;
use crate::decision::prompt::catalog::ex8_062::MINUS_2000_3;
use crate::decision::prompt::catalog::ex8_062::MINUS_2000_4;
use crate::decision::prompt::catalog::ex8_062::PLAY_FROM_TRASH_GATE;

/// "1 level 4 or lower [Nightmare Soldiers] trait Digimon card" (the free-play target from trash).
fn low_nso_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex8_062::TRAIT_EXACT_1.matches(&d)
}

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX8-062");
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

/// `[On Play]`/`[When Digivolving]`: activate "1 opponent Digimon gets -2000 DP for the turn" 4 times.
/// All 4 land before any §17 deletion settles (Q3950).
fn minus_2000_four_times(ctx: &Ctx) -> RunResult {
    minus_2000_next(ctx, 0)
}

fn minus_2000_next(ctx: &Ctx, step: usize) -> RunResult {
    let prompts = [&MINUS_2000_1, &MINUS_2000_2, &MINUS_2000_3, &MINUS_2000_4];
    let Some(prompt) = prompts.get(step).copied() else {
        return Ok(Outcome::Nothing);
    };
    // Each iteration re-reads the opponent board. The whole Then chain is one effect frame, so no
    // DP-zero deletion settles between choices.
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    let iid = match opp.len() {
        0 => None,
        1 => opp.first().cloned(),
        _ => ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, prompt)?,
    };
    match iid {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }],
            move |ctx, _| minus_2000_next(ctx, step + 1),
        )),
        None => minus_2000_next(ctx, step + 1),
    }
}

/// `[All Turns][Once Per Turn]`: when another Digimon (either side) is deleted, you may play 1
/// level-≤4 [Nightmare Soldiers] Digimon from your trash for free.
fn on_other_deleted(ctx: &ActivationCtx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    // Broadcast `Event::Deleted` — "OTHER Digimon" ⇒ exclude this instance. Either side (no owner gate).
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    play_one_card_from_zones_gated(ctx, &[Zone::Trash], low_nso_digimon, &PLAY_FROM_TRASH_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX8-062",
    name: "ピエモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual-colour = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[NSo] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::NSO],
    also_named: &["ピエモン"],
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
                "[On Play] [When Digivolving] Activate the effect below 4 times:・1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【登場時】【進化時】以下の効果を4回発揮する。・ターン終了まで、相手のデジモン1体をDP-2000。",
                "【登場時】【進化時】發揮以下的效果4次。・在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【登场时】【进化时】发动4次以下效果。\n・直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
                "[All Turns] [Once Per Turn] When other Digimon are deleted, you may play 1 level 4 or lower [NSo] trait Digimon card from your trash without paying the cost.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、自分のトラッシュから、特徴に「NSo」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，從我方廢卡區中，1張擁有「NSo」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当其它数码宝贝被消灭时，可以从我方的废弃区中，不支付费用登场1张拥有“NSo”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| minus_2000_four_times(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| minus_2000_four_times(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn deleted_facts(
        game: &Game,
        registry: &Registry,
        owner: Pid,
        iid: crate::Iid,
        top: &str,
    ) -> Option<crate::state::CardAtEvent> {
        let mut before = game.clone();
        for player in &mut before.players {
            player.battle.retain(|i| i.iid != iid);
        }
        before.players[owner]
            .battle
            .push(Instance::new(iid, vec![top.into()]));
        Some(
            crate::state::CardAtEvent::capture(&before, registry, iid).expect("deleted card facts"),
        )
    }

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A level-3 [NSo] Digimon in trash — the free-play target.
    static NSO_LOW: CardDef = CardDef {
        number: "T-NSO",
        name: "NsoLow",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A Lv.5 [NSo] source Piedmon ACE can digivolve onto via the [NSo]-trait special-dv line (Cost 3).
    static NSO5: CardDef = CardDef {
        number: "T-NSO5",
        name: "Nso5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A high-DP opponent Digimon so four -2000 buffs are all observable in its effective DP.
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPB",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // First activation begins a chained frame; later activations are read from its post-op board.
    #[test]
    fn four_minus_2000_same_target_before_settle() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-062"]));
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        // The single opponent Digimon is auto-picked (only 1 legal) — no answers needed.
        let no: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-062".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &no,
            0,
        );
        assert!(matches!(
            minus_2000_four_times(&ctx).expect("no pause"),
            crate::OutcomeData::ThenSequence { ops, .. }
                if matches!(&(ops.as_slice()), [crate::OpData::ModifyDp { iid: expected_instance_0, delta: -2000, .. }] if expected_instance_0.eq(&ctx.game.test_reference(2)))
        ));
    }

    // [On Play] no opponent Digimon → the whole effect no-ops.
    #[test]
    fn no_ops_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let no: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-062"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-062".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &no,
            0,
        );
        assert!(
            matches!(
                minus_2000_four_times(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no target ⇒ no ops"
        );
    }

    // [All Turns][OPT]: when another Digimon is deleted (either side), play 1 level-≤4 [NSo] Digimon
    // from trash for free. Revert-proof: the `iid != me` gate keeps a SELF-deletion from firing it.
    #[test]
    fn plays_low_nso_on_other_deletion() {
        let reg = Registry::new(vec![&CARD, &OPP, &NSO_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-062"]));
        g.players[0].trash = vec!["T-NSO".into()];
        // gate yes → play the [NSo] Digimon from trash (its only trash slot).
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-062".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    owner: 1,
                    iid: 99,
                    top: "T-OPP".into(),
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 1, 1, "T-OPP"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_other_deleted(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::PlayCardFromZone { .. })),
                "plays the low [NSo] Digimon from trash, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: effect[1] `[On Play]` — the same four -2000 body on the play trigger.
    #[test]
    fn engine_play_lands_four_minus_2000() {
        let reg = Registry::new(vec![&CARD, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // play cost 7 → 3 left
        g.next_iid = 40;
        g.players[0].hand = vec!["EX8-062".into()];
        g.players[1].battle.push(inst(2, &["T-OPPB"])); // the only opponent Digimon → picks auto-resolve
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000,
            "[On Play] landed four -2000 DP (12000 → 4000)"
        );
        assert_eq!(c.memory, 10 - 7, "the play cost was paid");
    }

    #[test]
    fn four_choices_are_fresh_before_zero_dp_settles() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX8-062".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        g.players[1].battle.push(inst(3, &["T-OPPB"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(crate::effective_dp(e.game(), &reg, 2), 4000);
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 2));
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(crate::effective_dp(e.game(), &reg, 2), 0);
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 2));
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 2));
    }

    // Box coverage: effect[3] `[All Turns][OPT]` — an OTHER Digimon dies in battle and
    // Piedmon replays a ≤Lv.4 [NSo] Digimon from the trash for free.
    #[test]
    fn other_deletion_plays_low_nso_through_engine() {
        let reg = Registry::new(vec![&CARD, &OPP, &NSO_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-062"])); // 12000 attacker
        g.players[0].trash = vec!["T-NSO".into()];
        let mut foe = inst(20, &["T-OPP"]); // 6000 → loses the battle
        foe.suspended = true; // §11-2-6
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the sole [NSo] trash candidate
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the other Digimon was deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NSO")),
            "the ≤Lv.4 [NSo] Digimon was replayed from the trash"
        );
        assert_eq!(c.memory, 3, "the trash play was free");
    }

    // Box coverage: effect[0], the `{Hand}[Counter]` ＜Blast Digivolve＞ — the counter
    // window opens while the OPPONENT attacks, and the source digivolves into this card for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &NSO5, &NSO_LOW, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -10; // p0-axis: memory sits on the turn player's side (§16-16)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-NSO5"])); // the blast source (Lv.5 [NSo])
        let mut victim = inst(4, &["T-NSO"]);
        victim.suspended = true; // the attack target
        g.players[0].battle.push(victim);
        g.players[0].hand = vec!["EX8-062".into()];
        // The trash is left EMPTY so the resulting deletion cannot open effect[3]'s gate.
        g.players[1].battle.push(inst(10, &["T-OPPB"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(4),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
            panic!("expected the printed digivolution conditions");
        };
        let selected = labels
            .iter()
            .position(|label| label.en.contains("[NSo]"))
            .expect("the original trait condition is offered");
        assert_eq!(
            e.answer_choice(Answer::Number(selected as i32)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX8-062"),
            "blast-digivolved onto the source"
        );
        assert!(c.players[0].hand.is_empty(), "the card left the hand");
        assert_eq!(c.memory, -10, "＜Blast Digivolve＞ pays no cost");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            4000,
            "the resulting [When Digivolving] landed four -2000 DP on the attacker"
        );
    }

    // Self-deletion does NOT fire the box ("OTHER Digimon").
    #[test]
    fn self_deletion_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &NSO_LOW]);
        let no: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-062"]));
        g.players[0].trash = vec!["T-NSO".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-062".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    owner: 0,
                    iid: 1,
                    top: "EX8-062".into(),
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 1, "EX8-062"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                on_other_deleted(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "this Digimon's own deletion does not trigger the box"
        );
    }

    // ENGINE-DRIVEN (proves the `When::WhenDigivolving` binding, not just the handler fn): digivolve
    // Piedmon ACE onto a Lv.5 [NSo] source via the special-dv trait line, and confirm the real trigger
    // sweep fires `minus_2000_four_times` — the opponent Digimon's effective DP drops by 8000 (4 ×
    // -2000). Deleting effect[1]'s `When::WhenDigivolving` entry would leave this test failing.
    #[test]
    fn engine_digivolve_lands_four_minus_2000() {
        let reg = Registry::new(vec![&CARD, &NSO5, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-NSO5"])); // the Lv.5 [NSo] dv source
        g.players[0].hand = vec!["EX8-062".into()];
        g.players[1].battle.push(inst(2, &["T-OPPB"])); // a single opponent Digimon (auto-picked ×4)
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Only 1 opponent Digimon → the -2000 picks auto-resolve, but stay robust.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-062")),
            "Piedmon ACE digivolved onto the source"
        );
        // 12000 base − 4 × 2000 = 4000 effective DP on the opponent Digimon.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000,
            "[When Digivolving] landed four -2000 DP on the opponent Digimon (trigger binding fired)"
        );
    }
}
