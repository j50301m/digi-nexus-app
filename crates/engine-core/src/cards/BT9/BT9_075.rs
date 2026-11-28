//! BT9-075 DexDorugamon (X Antibody)（デクスドルガモン） — Purple/Black Digimon, Lv.4, DP 6000, play cost 6, Champion,
//! [Undead]/[X Antibody], Virus.
//! Digivolve: Purple/Black Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Dorugamon]
//!         [When Digivolving] You may trash 1 card with [Dex] or [DeathX] in its name or [X Antibody]
//!         in its traits in your hand to gain 1 memory.
//!         [When Digivolving] If this Digimon has [Dorugamon] in its digivolution cards or is
//!         digivolving from the trash, 1 of your Digimon gains ＜Blocker＞ and ＜Retaliation＞ until
//!         the end of your opponent's turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-7.

use crate::card_query::catalog::bt9_075 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_075::GRANT_PICK;
use crate::decision::prompt::catalog::bt9_075::TRASH_GATE;
use crate::decision::prompt::catalog::bt9_075::TRASH_PICK;

/// "[Dex] or [DeathX] in its name or [X Antibody] in its traits" — name CONTAINS (alias-aware) OR
/// the [X-Antibody] TRAIT. (The trash-cost filter; ANY card type.)
fn dex_deathx_name_or_xab_trait(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_1.matches(&d)
        || crate::card_query::catalog::bt9_075::TRAIT_EXACT_1.matches(&d)
}

/// "[Dorugamon] in its digivolution cards" — a NAME check (alias-aware) over the under-cards (every
/// stack position below the top).
fn has_dorugamon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_DORUGAMON.matches(&d))
    })
}

const WHEN_DIGIVOLVING_TRASH_FOR_MEMORY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| dex_deathx_name_or_xab_trait(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 1,
        }]))
    }),
});

fn when_digivolving_grant_blocker_retaliation(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Dorugamon] in its digivolution cards OR is digivolving from the trash"
    // M8: the from-trash half reads `Event::Digivolved.from_trash` off the trigger.
    let from_trash = matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    );
    if !has_dorugamon_under(ctx, me) && !from_trash {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Retaliation,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-075",
    name: "デクスドルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ドルガモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::X_ANTIBODY],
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
                "[When Digivolving] You may trash 1 card with [Dex] or [DeathX] in its name or [X Antibody] in its traits in your hand to gain 1 memory.",
                "【進化時】自分の手札から、名称に「デクス」を含むか特徴に「X抗体」を持つカード1枚を破棄することで、メモリー+1。",
                "【進化時】從我方手牌中，廢除1張名稱包含「死X(死亡)」或擁有「X抗體」特徵的卡片，記憶體+1。",
                "【进化时】可从我方手牌中丢弃1张名称中包含“死X”或拥有“X抗体”特征的卡牌，并使内存值+1。",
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
                "[When Digivolving] If this Digimon has [Dorugamon] in its digivolution cards or is digivolving from the trash, 1 of your Digimon gains ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent’s turn.",
                "【進化時】このデジモンの進化元に「ドルガモン」があるか、トラッシュから進化していたとき、次の相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
                "【進化時】此數碼寶貝的進化元中有「多路加獸」，或從廢卡區中進化時，在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》和《同行》。",
                "【进化时】当此数码宝贝的进化源中存在“多路加兽”，或从废弃区中进化时，直到下个对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》和《同归于尽》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_TRASH_FOR_MEMORY_STAGES,
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_grant_blocker_retaliation(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DORUGAMON: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static XAB_HAND: CardDef = CardDef {
        number: "T-XAB",
        name: "Xabmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static PLAIN_HAND: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-Dorugamon Lv.3 base (so the grant box's "[Dorugamon] under" gate fails).
    static OTHER3: CardDef = CardDef {
        number: "T-O3",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A driver whose `[Main]` digivolves the source iid 1 into trash card 0 (free), to exercise the
    // from-trash OR-branch (`Event::Digivolved.from_trash`).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EffectDigivolveFromTrash {
                            target: ctx.game.test_reference(1),
                            trash_index: 0,
                            payment: Payment::WithoutPaying,
                            controller: 0,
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
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [When Digivolving] over a [Dorugamon]: trash an X-Antibody hand card → +1 memory, then grant.
    #[test]
    fn digivolving_over_dorugamon_trashes_for_memory_and_grants() {
        let reg = Registry::new(vec![&CARD, &DORUGAMON, &XAB_HAND, &PLAIN_HAND]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DORU"]));
        g.players[0].hand = vec!["BT9-075".into(), "T-XAB".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let before = crate::memory_from(&g, 0);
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the X-Antibody
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // grant onto self
                // DORUGAMON now satisfies both the split colour line and the named
                // [Dorugamon] cost-0 line — pick index 0 (the sorted-distinct costs are [0, 3]),
                // keeping this test's "the digivolve was free" framing.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-XAB"),
            "the X-Antibody hand card was trashed"
        );
        // +1 from the effect (the §8-1-3 draw doesn't change memory); the digivolve was free (cost 0 line).
        assert!(
            crate::memory_from(c, 0) > before,
            "gained memory from the trash-cost box"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker)
                && crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "the chosen Digimon gained ＜Blocker＞ + ＜Retaliation＞"
        );
    }

    // [When Digivolving] NOT over a [Dorugamon]: the grant box's gate fails (no [Dorugamon] under,
    // and from-trash detection is deferred) → no keyword grant.
    #[test]
    fn digivolving_without_dorugamon_does_not_grant() {
        let reg = Registry::new(vec![&CARD, &OTHER3, &PLAIN_HAND]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-O3"]));
        g.players[0].hand = vec!["BT9-075".into()]; // no trait card to trash for memory
        g.players[0].deck = vec!["T-PLN".into(); 3];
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
            assert!(
                !matches!(kind, DecisionKind::ChooseDigimon { .. }),
                "no grant pick without [Dorugamon] under"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "no ＜Blocker＞ granted"
        );
    }

    // M8: the from-trash OR-branch fires even WITHOUT a [Dorugamon] under-card — a
    // from-trash digivolve into BT9-075 sets `Event::Digivolved.from_trash`, so the grant box runs.
    #[test]
    fn digivolving_from_trash_grants_without_dorugamon() {
        let reg = Registry::new(vec![&CARD, &OTHER3, &DRIVER, &PLAIN_HAND]);
        let mut g = base();
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-O3"])); // the from-trash digivolve SOURCE (no Dorugamon under)
        g.players[0].battle.push(inst(2, &["T-DRV"])); // drives the from-trash digivolve
        g.players[0].trash = vec!["BT9-075".into()]; // digivolve into THIS from the trash
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The trash-cost box has no trait hand card → skipped; only the grant pick appears.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("BT9-075"),
            "digivolved from the trash"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker)
                && crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "the from-trash OR-branch granted ＜Blocker＞ + ＜Retaliation＞"
        );
    }
}
