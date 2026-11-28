//! EX12-063 Karakurumon.
//! digimon; purple, green; play cost 7; level 5; DP 7000.
//! Traits: Puppet, Shambala, TB.
//! Form: Ultimate. Attribute: Data.
//! Digivolve:
//! purple/green Lv.4: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Non-white Lv.4 w/[Puppet]/[Shambala] trait: Cost 3
//! [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.[On Deletion] You may play 1 level 4 or lower [Puppet] or [TB] trait Digimon card from your trash without paying the cost.
//! [Special Play Condition] Assembly -2: Lv.4 or lower [Puppet]/[TB] trait card
//! Inherited:
//! [On Deletion] You may play 1 level 4 or lower [Puppet] or [TB] trait Digimon card from your trash without paying the cost.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_063::LOCK_PICK;
use crate::decision::prompt::catalog::ex12_063::PLAY_GATE;
use crate::decision::prompt::catalog::ex12_063::SUSPEND_PICK;

/// The SDC line: a NON-WHITE Lv.4 card with the [Puppet] or [Shambala] trait.
fn nonwhite_lv4_puppet_or_shambala(d: &LiveCard<'_>) -> bool {
    !d.has_color(Color::White)
        && d.is_level(4)
        && (crate::card_query::catalog::ex12_063::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_063::TRAIT_EXACT_2.matches(&d))
}

/// The Assembly slot: a Lv.≤4 [Puppet]/[TB]-trait card.
fn assembly_lv4_puppet_or_tb(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::ex12_063::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_063::TRAIT_EXACT_3.matches(&d))
}

/// The [On Deletion] trash-play spec: a Lv.≤4 [Puppet]/[TB]-trait DIGIMON card.
fn lv4_puppet_or_tb_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::ex12_063::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_063::TRAIT_EXACT_3.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent D-or-T, then 1 of their D-or-T can't
/// unsuspend until their turn ends (Q6861: independent picks).
fn suspend_then_lock(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let pool = |unsuspended_only: bool| -> Vec<Iid> {
        ctx.game
            .battle(opp)
            .filter(|i| !unsuspended_only || !i.suspended())
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    };
    let mut ops = Vec::new();
    let suspendable = pool(true);
    if !suspendable.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(suspendable, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Suspend { iid });
    }
    if ops.is_empty() {
        return lock_one(ctx, opp);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        lock_one(ctx, opp)
    }))
}

fn lock_one(ctx: &Ctx, opp: Pid) -> RunResult {
    let mut ops = Vec::new();
    let lockable: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    if !lockable.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(lockable, 1, 1, &LOCK_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// `[On Deletion]` (top AND inherited): may play 1 Lv.≤4 [Puppet]/[TB] Digimon card from the
/// trash free.
fn on_deletion_trash_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], lv4_puppet_or_tb_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-063",
    name: "カラクルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // The WHOLE SDC line (the "non-white" negative colour needs a pred; both trait
    // alternatives fold into it).
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: None,
        from_pred: Some(nonwhite_lv4_puppet_or_shambala),
        cost: 3,
        condition: |_| true,
    }],
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: assembly_lv4_puppet_or_tb,
            count: 1,
        }]),
        distinct_names: false,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower [Puppet] or [TB] trait Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴「パペット型」/「TB」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「玩偶型」/「TB」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“玩偶型”/“TB”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower [Puppet] or [TB] trait Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴「パペット型」/「TB」を持つLv.4以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「玩偶型」/「TB」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“玩偶型”/“TB”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_lock(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_trash_play(ctx),
            },
        ),
        // The IDENTICAL inherited [On Deletion] box (fires while 063 is a digivolution card).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_trash_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static SMALL: CardDef = CardDef {
        number: "T-SMALL63",
        name: "T-SMALL63",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER63",
        name: "T-TAMER63",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Puppet] — the [On Deletion] trash-play target.
    static PUP3: CardDef = CardDef {
        number: "T-PUP363",
        name: "T-PUP363",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE63",
        name: "T-BASE63",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST63",
        name: "T-HOST63",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 1.
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL63",
        name: "T-OPPDEL63",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &SMALL,
            &OPP_TAMER,
            &PUP3,
            &OPP_DELETER,
            &BASE4,
            &HOST,
        ])
    }

    // Q6861: suspend one card, lock a DIFFERENT one.
    #[test]
    fn on_play_suspends_one_and_locks_another() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-063".into()];
        g.players[1].battle = vec![
            inst(10, &["T-SMALL63"]),
            inst(11, &["T-TAMER63"]),
            inst(12, &["T-SMALL63"]),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // suspend the Digimon
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![11])); // lock the TAMER (Q6861: a different card)
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the picked Digimon was suspended"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the DIFFERENT Tamer can't unsuspend until their turn ends"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 12).is_empty(),
            "the third card is untouched"
        );
        assert_eq!(c.memory, 8 - 7, "hard play pays 7");
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card suspends 1 opponent, then locks a different one.
    #[test]
    fn when_digivolving_suspends_one_and_locks_another() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-BASE63"])); // Purple Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-063".into()];
        g.players[1].battle = vec![
            inst(10, &["T-SMALL63"]),
            inst(11, &["T-TAMER63"]),
            inst(12, &["T-SMALL63"]),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // suspend the Digimon
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![11])); // lock the TAMER (Q6861: a different card)
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the picked Digimon was suspended"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the DIFFERENT Tamer can't unsuspend until their turn ends"
        );
    }

    // Box coverage: the INHERITED [On Deletion] (effect[3]) — fires when the HOST (not
    // this card) is deleted while EX12-063 is buried underneath, still offering the free trash
    // play. The existing test above only ever exercises the TOP registration (effect[2]).
    #[test]
    fn inherited_on_deletion_plays_from_trash_when_buried() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["EX12-063", "T-HOST63"])); // buried → inherited box live
        g.players[0].trash = vec!["T-PUP363".into()];
        g.players[1].battle.push(inst(10, &["T-OPPDEL63"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the inherited [On Deletion] gate pauses"
        );
        r = e.answer_choice(Answer::Indices(vec![0])); // the sole trash candidate
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-PUP363")),
            "the [Puppet] Lv.3 was played from the trash free"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "EX12-063"),
            "the deleted host's whole stack (incl. buried 063) reached the trash"
        );
    }

    #[test]
    fn on_deletion_plays_a_lv4_or_lower_puppet_from_trash_free() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["EX12-063"]));
        g.players[0].trash = vec!["T-PUP363".into()];
        g.players[1].battle.push(inst(10, &["T-OPPDEL63"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the [On Deletion] gate pauses"
        );
        r = e.answer_choice(Answer::Indices(vec![0])); // the sole trash candidate
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-PUP363")),
            "the [Puppet] Lv.3 was played from the trash free"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "EX12-063"),
            "the deleted 063 itself reached the trash (Lv.5 — never a candidate)"
        );
        assert!(c.players[0].trash.iter().all(|t| t != "T-PUP363"));
    }

    #[test]
    fn sdc_pred_excludes_white_and_static_shape() {
        static WHITE_PUP4: CardDef = CardDef {
            number: "T-WPUP63",
            name: "T-WPUP63",
            card_type: CardType::Digimon,
            colors: &[Color::White, Color::Green],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::PUPPET],
            ..CardDef::EMPTY
        };
        static GRN_SHAM4: CardDef = CardDef {
            number: "T-GSHAM63",
            name: "T-GSHAM63",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::SHAMBALA],
            ..CardDef::EMPTY
        };
        static GRN_SHAM5: CardDef = CardDef {
            number: "T-GSHAM563",
            name: "T-GSHAM563",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            traits: &[crate::TypeTrait::SHAMBALA],
            ..CardDef::EMPTY
        };
        assert!(
            !nonwhite_lv4_puppet_or_shambala(&LiveCard::loose(&WHITE_PUP4)),
            "a White-dual Lv.4 [Puppet] is WHITE — excluded"
        );
        assert!(
            nonwhite_lv4_puppet_or_shambala(&LiveCard::loose(&GRN_SHAM4)),
            "green Lv.4 [Shambala] qualifies"
        );
        assert!(
            !nonwhite_lv4_puppet_or_shambala(&LiveCard::loose(&GRN_SHAM5)),
            "Lv.5 fails the Lv.4 slot"
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "the SDC rides the pred, not a DigivolveReq line"
        );
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        assert_eq!(CARD.assembly.as_ref().map(|a| a.discount), Some(2));
        assert_eq!(
            CARD.effects[3].active_at,
            ActiveAt::Inherited,
            "the inherited [On Deletion]"
        );
        assert_eq!(CARD.effects[3].when, When::OnDeletion);
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source deliberately FAILS every printed
    // requirement, so the line that got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ピノッキモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::PUPPET],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX12-063".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-063"),
            "digivolved onto the source"
        );
    }

    // The "non-white" half is a question about the source AS IT STANDS. A blue Lv.4
    // [Puppet] that an effect turned white IS white (Q2080: the rewritten colour is the card's
    // colour), so the cost-3 line closes; the printed Purple / Green Lv.4 lines never applied to a
    // Blue/White source, so the digivolution is refused outright.
    //
    // Revert proof: put the printed read back in `nonwhite_lv4_puppet_or_shambala` —
    //   `!d.printed_colors().contains(&Color::White)` — and this test goes red (the source prints
    //   Blue, so the line is offered and the digivolution completes for 3 memory).
    #[test]
    fn sdc_pred_refuses_a_source_an_effect_turned_white() {
        static BLUE_PUP4: CardDef = CardDef {
            number: "T-BPUP63",
            name: "Blueピノッキモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::PUPPET],
            ..CardDef::EMPTY
        };
        static FILL: CardDef = CardDef {
            number: "T-BFILL63",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_PUP4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        let mut src = Instance::new(1, vec!["T-BPUP63".to_string()]);
        src.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::White),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX12-063".into()];
        g.players[0].deck = vec!["T-BFILL63".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let c = e.committed();
        assert_eq!(r, StepResult::Idle, "no decision was ever raised");
        assert_eq!(c.memory, 10, "no line qualified, so nothing was paid");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX12-063".to_string()),
            "the digivolution was refused"
        );
    }
}
