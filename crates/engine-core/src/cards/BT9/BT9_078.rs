//! BT9-078 DexDoruGreymon (X Antibody)（デクスドルグレモン） — Purple/Black Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Undead]/[X Antibody], Virus.
//! Digivolve: Purple/Black Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [DoruGreymon]
//!         [When Digivolving] You may trash 1 card with [Dex] or [DeathX] in its name or [X Antibody]
//!         in its traits in your hand to gain 1 memory.
//!         [When Digivolving] If this Digimon has [DoruGreymon] in its digivolution cards or is
//!         digivolving from the trash, delete 1 of your opponent's level 4 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: the SAME trash-1-for-1-memory cost box as BT9-075 (a §15-7 "you
//!   may, by trashing 1 [Dex]/[DeathX]-name OR [X-Antibody]-trait hand card, gain 1 memory").

use crate::card_query::catalog::bt9_078 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_078::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_078::TRASH_GATE;
use crate::decision::prompt::catalog::bt9_078::TRASH_PICK;

/// "[Dex] or [DeathX] in its name or [X Antibody] in its traits" — name CONTAINS (alias-aware) OR
/// the [X-Antibody] TRAIT.
fn dex_deathx_name_or_xab_trait(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_1.matches(&d)
        || crate::card_query::catalog::bt9_078::TRAIT_EXACT_1.matches(&d)
}

/// "[DoruGreymon] in its digivolution cards" — a NAME check (alias-aware) over the under-cards.
fn has_dorugreymon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_DORUGREYMON.matches(&d))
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

fn when_digivolving_delete_le4(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [DoruGreymon] in its digivolution cards OR is digivolving from the trash"
    // M8: the from-trash half reads `Event::Digivolved.from_trash` off the trigger.
    let from_trash = matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    );
    if !has_dorugreymon_under(ctx, me) && !from_trash {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-078",
    name: "デクスドルグレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ドルグレモン"),
            cost: 1, // [Digivolve] 1 from [DoruGreymon]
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
                "[When Digivolving] If this Digimon has [DoruGreymon] in its digivolution cards or is digivolving from the trash, delete 1 of your opponent’s level 4 or lower Digimon.",
                "【進化時】このデジモンの進化元に「ドルグレモン」があるか、トラッシュから進化していたとき、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【進化時】此數碼寶貝的進化元中有「多路龍獸」，或從廢卡區中進化時，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【进化时】当此数码宝贝的进化源中存在“多路暴龙兽”，或从废弃区中进化时，消灭对方1只等级不高于Lv.4的数码宝贝。",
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
                run: |ctx| when_digivolving_delete_le4(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DORUGREYMON: CardDef = CardDef {
        number: "T-DG",
        name: "ドルグレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OTHER4: CardDef = CardDef {
        number: "T-O4",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static DEX_HAND: CardDef = CardDef {
        number: "T-DEX",
        name: "デクスHandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opponentfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opponentfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    // [When Digivolving] over a [DoruGreymon]: trash a [Dex]-name hand card → +1 memory, delete opp ≤4.
    #[test]
    fn digivolving_over_dorugreymon_trashes_and_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &DORUGREYMON, &DEX_HAND, &OPP4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DG"]));
        g.players[0].hand = vec!["BT9-078".into(), "T-DEX".into()];
        g.players[0].deck = vec!["T-DEX".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // DORUGREYMON (Purple Lv.4) now satisfies both the split Purple colour
                // line and the named [DoruGreymon] line — pick either (index 0); this test doesn't
                // check the exact cost paid.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DEX"),
            "the [Dex] hand card was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent level-4 Digimon deleted"
        );
    }

    // [When Digivolving] over a [DoruGreymon]: a level-5 opponent isn't a valid delete target.
    #[test]
    fn digivolving_does_not_delete_level5() {
        let reg = Registry::new(vec![&CARD, &DORUGREYMON, &OPP5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DG"]));
        g.players[0].hand = vec!["BT9-078".into()]; // no trait card → trash box skipped
        g.players[0].deck = vec!["T-DEX".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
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
                "no delete pick when no ≤4 opponent exists"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-5 opponent stays"
        );
    }

    // [When Digivolving] NOT over a [DoruGreymon]: the delete box's gate fails → nothing deleted.
    #[test]
    fn digivolving_without_dorugreymon_does_not_delete() {
        let reg = Registry::new(vec![&CARD, &OTHER4, &OPP4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-O4"]));
        g.players[0].hand = vec!["BT9-078".into()];
        g.players[0].deck = vec!["T-DEX".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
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
                "no delete pick without [DoruGreymon] under"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent ≤4 not deleted"
        );
    }
}
