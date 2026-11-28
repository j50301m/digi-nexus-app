//! EX6-054 Lucemon: Chaos Mode（ルーチェモン：フォールダウンモード） — Purple/Yellow Digimon, Lv.5, DP 13000, play cost 13, Ultimate,
//!   Virus, [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple/Yellow Lv.4: Cost 8. [Special Digivolution Condition] [Digivolve] [Lucemon]:
//!   Cost 6.
//! [Effect]
//!   [On Play] [When Digivolving] Your opponent may delete 1 of their Digimon or Tamers. If this
//!     effect didn't delete, trash the top card of their security stack and ＜Recovery +1 ≪Deck≫＞.
//!   [All Turns] When this Digimon would leave the battle area, by returning 1 [Lucemon] from its
//!     digivolution cards or your trash to the bottom of the deck, you may play 1 [Lucemon: Satan
//!     Mode] or 1 level 6 [Seven Great Demon Lords] trait Digimon card from your trash without
//!     paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3787, Q3788, Q3789, Q3790.

use crate::card_query::catalog::ex6_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_054::COST_GATE;
use crate::decision::prompt::catalog::ex6_054::COST_SOURCE_MODE;
/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_054::OPP_DELETE_PICK;
// Mode labels: index 0 = digivolution cards, 1 = trash (order preserved).
use crate::decision::prompt::catalog::ex6_054::MODE_FROM_DV;
use crate::decision::prompt::catalog::ex6_054::MODE_FROM_TRASH;
use crate::decision::prompt::catalog::ex6_054::PLAY_PICK;

/// The play payoff filter: a [Lucemon: Satan Mode]-named card OR a Lv.6 Digimon with the
/// [Seven Great Demon Lords] trait.
fn play_target_ok(d: LiveCard<'_>) -> bool {
    if d.printed_card_type() != CardType::Digimon {
        return false;
    }
    query::NAME_EXACT_1.matches(&d)
        || (d.printed_level().equal_to(6)
            && crate::card_query::catalog::ex6_054::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]` shared body.
fn on_play_when_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // "Your opponent may delete 1 of their Digimon or Tamers" — the OPPONENT chooses among THEIR OWN
    // battle-area Digimon and Tamers (BT4-075 opponent-chooser idiom, optional 0-or-1).
    let opts: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    // The opponent picks (0-or-1). No candidate ⇒ they can't delete ⇒ the else fires (Q3788).
    let chosen = if opts.is_empty() {
        Vec::new()
    } else {
        ctx.pick_from_iids_for_prompt(opp, opts, 0, 1, &OPP_DELETE_PICK)?
    };
    let me = ctx.controller;
    // "If this effect didn't delete" (Q3788 — declined, no candidate, or the chosen card was not
    // actually deleted): the ACTIVATOR (Q3787) trashes the top of the OPPONENT's security AND
    // ＜Recovery +1 ≪Deck≫＞ their OWN security from the deck top.
    delete_or_else(ctx, chosen.first().cloned(), move |_ctx| {
        Ok(Outcome::Sequence(vec![
            Op::TrashSecurityTop { player: opp, n: 1 },
            Op::ToSecurityFromDeck { player: me, n: 1 },
        ]))
    })
}

/// `[All Turns]` would-leave (any cause, Q3789) rider — runs ops but does NOT prevent the leave.
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| matches!(ctx.event.clone(), Event::WouldLeave { iid, .. } if ctx.self_iid.clone() == Some(iid.clone())),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::Either {
            first: (
                &MODE_FROM_DV,
                AlternativeCost::ReturnSelfDigivolutionToDeck {
                    accept: |d| query::NAME_EXACT_LUCEMON.matches(&d),
                },
            ),
            second: (
                &MODE_FROM_TRASH,
                AlternativeCost::ReturnOwnTrashToDeck {
                    accept: |d| query::NAME_EXACT_LUCEMON.matches(&d),
                },
            ),
            prompt: &COST_SOURCE_MODE,
        },
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            // "you may play" (Q3790 — optional even after the cost is paid), read on the trash the cost
            // left.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(play_target_ok))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(index) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .map(|(i, _)| *i)
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX6-054",
    name: "ルーチェモン：フォールダウンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    // Printed "Purple/Yellow Lv.4 cost 8" = §4-24 colour OR → two single-colour lines (a source that
    // is purple OR yellow qualifies). `DigivolveReq.colors` is AND-all, so `&[Purple,Yellow]` would
    // wrongly require BOTH colours.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 8,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 8,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Lucemon]: Cost 6 (name-exact, §2-3-1-2).
        DigivolveReq {
            cost: 6,
            name_exact: Some("ルーチェモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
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
                "[On Play] [When Digivolving] Your opponent may delete 1 of their Digimon or Tamers. If this effect didn't delete, trash the top card of their security stack and ＜Recovery +1 ≪Deck≫＞.",
                "【登場時】【進化時】相手は相手のデジモン/テイマー1体を消滅できる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄し、≪リカバリー+1《デッキ》≫。",
                "【登場時】【進化時】對方可以消滅對方1隻數碼寶貝/馴獸師。若以此效果沒有消滅，從對方安全區最上面廢除1張卡片，並《復活+1《卡組》》。",
                "【登场时】【进化时】对方可以消灭其1只数码宝贝/驯兽师。若通过此效果没有消灭，则丢弃对方安防区最上方的1张卡牌，并《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, by returning 1 [Lucemon] from its digivolution cards or your trash to the bottom of the deck, you may play 1 [Lucemon: Satan Mode] or 1 level 6 [Seven Great Demon Lords] trait Digimon card from your trash without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元か自分のトラッシュの「ルーチェモン」1枚をデッキの下に戻すことで、自分のトラッシュから、「ルーチェモン：サタンモード」か特徴に「七大魔王」を持つLv.6のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，將1張此數碼寶貝的進化元中或我方廢卡區中的「光明獸」放回卡組下面，從我方廢卡區中，1張「光明獸：撒旦型態」或擁有「七大魔王」特徵Lv.6的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可将此数码宝贝进化源中或我方废弃区中的1张“光明兽”放回到卡组最下方，并可以从我方的废弃区中，不支付费用登场1张“光明兽：撒旦形态”或拥有“七大魔王”特征的Lv.6数码宝贝卡牌。",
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
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
        // [All Turns] would-leave rider (runs ops, does NOT prevent).
        Effect::staged(
            When::WouldLeaveSelf,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static SATAN: CardDef = CardDef {
        number: "T-SATAN",
        name: "ルーチェモン：サタンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Seven Great Demon Lords] Digimon whose name does NOT contain "ルーチェモン" — a valid PLAY
    // payoff but NOT a [Lucemon] cost source.
    static SGDL6: CardDef = CardDef {
        number: "T-SGDL6",
        name: "Demonlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // A [Main] helper that deletes iid 1 — a would-leave the [All Turns] box rides.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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

    // [On Play] (effect index 0): the same body off a from-hand play — the opponent declines, so the
    // activator trashes their security top and ＜Recovery +1＞s their own.
    #[test]
    fn on_play_else_trashes_opp_security_and_recovers() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP, &SEC]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX6-054".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()]; // for the ＜Recovery＞
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![])], // the opponent declines to delete one of their own
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent kept their Digimon"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "…so their security top was trashed"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "…and the activator ＜Recovery +1＞'d"
        );
        assert_eq!(c.memory, -3, "the printed play cost was paid");
    }

    // [All Turns] would-leave (effect index 2) END-TO-END: an effect deletion returns the [Lucemon]
    // digivolution card to the deck bottom and plays [Lucemon: Satan Mode] from the trash for free.
    #[test]
    fn effect_deletion_returns_lucemon_and_plays_satan_mode() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &SATAN, &DELETER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LUCE", "EX6-054"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[0].trash = vec!["T-SATAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the [Lucemon] digivolution card (the "by X" cost)
                Answer::Indices(vec![0]), // the trash [Lucemon: Satan Mode]
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SATAN")),
            "[Lucemon: Satan Mode] was played from the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-LUCE"),
            "the [Lucemon] cost card went to the BOTTOM of the deck"
        );
        assert_eq!(c.memory, 10, "the free play cost no memory");
    }

    #[test]
    fn would_leave_may_be_refused_before_choosing_a_cost_source() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &SATAN, &DELETER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LUCE", "EX6-054"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[0].trash = vec!["T-SATAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "refusing the cost leaves Lucemon: Chaos Mode to the original deletion"
        );
        assert!(
            c.players[0].trash.iter().any(|c| c == "T-LUCE"),
            "refusing preserves the digivolution card that would have paid the cost"
        );
    }

    // [On Play] else: the opponent DECLINES to delete (min 0) → the activator trashes the top of the
    // opponent's security AND ＜Recovery +1＞ their own security (Q3787/Q3788).
    #[test]
    fn else_trashes_opp_security_and_recovers_when_opp_declines() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP, &SEC]);
        let mut g = base_game();
        // Lucemon:CM digivolves from the [Lucemon] base (fires [When Digivolving]).
        g.players[0].battle.push(inst(1, &["T-LUCE"]));
        g.players[0].hand = vec!["EX6-054".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()]; // for the ＜Recovery＞
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The Purple/Yellow §4-24 colour lines + the name-exact [Lucemon] line are all legal
                // for a Purple Lv.4 [Lucemon] source → a line-cost ChooseMode; take the cheapest.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon survives (declined)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's security top was trashed"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the activator ＜Recovery +1＞'d their own security"
        );
    }

    // [On Play]: the opponent DELETES one of their own → no trash / no ＜Recovery＞ (the else skips).
    #[test]
    fn opponent_deletes_own_skips_else() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &OPP, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-LUCE"]));
        g.players[0].hand = vec!["EX6-054".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The §4-24 colour lines + the name-exact [Lucemon] line are all legal for the
                // Purple Lv.4 [Lucemon] source → a line-cost ChooseMode; take the cheapest.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent deleted their own Digimon"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the opponent's security is untouched (delete happened)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no ＜Recovery＞ (the delete happened)"
        );
    }

    // Q3788: the opponent's only Digimon "isn't affected by your opponent's effects" —
    // they may still choose it, the deletion is blocked, and "if this effect didn't delete" is
    // read from the applied report ⇒ the activator trashes their security top and ＜Recovery +1＞s.
    #[test]
    fn else_fires_when_the_opponent_chooses_their_effect_immune_digimon() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMMOPP",
            name: "Immuneoppmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LUCEMON, &IMMUNE, &SEC]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX6-054".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-IMMOPP"]));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])], // the opponent chooses their immune Digimon
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune Digimon was chosen but not deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "this effect didn't delete ⇒ their security top was trashed"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "…and the activator ＜Recovery +1＞'d (Q3787)"
        );
    }

    // [All Turns] would-leave: by returning a [Lucemon] from the digivolution cards to the deck
    // bottom, play [Lucemon: Satan Mode] from the trash for free. Drive the body via Ctx::new.
    #[test]
    fn would_leave_returns_lucemon_and_plays_satan_mode() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &SATAN]);
        // Only the digivolution cards hold an EXACT [Lucemon] cost source (the trash "Lucemon: Satan
        // Mode" is NOT the exact card "ルーチェモン" — §2-3-1-2), so the cost-source zone is forced to the
        // digivolution cards with NO ChooseMode: opt into the cost → pick the dv [Lucemon] →
        // yes(play) → pick the play card.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the dv [Lucemon] (the single grouped candidate)
            Answer::Indices(vec![0]), // the trash [Lucemon: Satan Mode]
        ];
        let mut g = base_game();
        // Lucemon:CM with a [Lucemon] digivolution card under it.
        g.players[0].battle.push(inst(1, &["T-LUCE", "EX6-054"]));
        g.players[0].trash = vec!["T-SATAN".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-054".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::default(),
            },
            When::WouldLeaveSelf,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let out = CARD.effects[2].test_run(&ctx).expect("no pause");
        let ops = common::flatten_paid(&ctx, out);
        assert!(
            ops.iter().any(|op| matches!(
                op,
                crate::OpData::ReturnDigivolutionCardsToDeckBottom { host: 1, .. }
            )),
            "returns the [Lucemon] dv card to the deck bottom (cost), got {ops:?}"
        );
        assert!(
            ops.iter().any(|op| matches!(
                op,
                crate::OpData::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    zone: Zone::Trash,
                    ..
                }
            )),
            "plays [Lucemon: Satan Mode] from the trash for free, got {ops:?}"
        );
    }

    // [All Turns] would-leave: no [Lucemon] cost source anywhere → the whole "you may" is skipped
    // (the trash holds a Lv.6 SGDL payoff, but that is NOT a [Lucemon] and can't pay the "by X").
    #[test]
    fn would_leave_skipped_without_lucemon_cost_source() {
        let reg = Registry::new(vec![&CARD, &SGDL6]);
        let no_answers: [Answer; 0] = [];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-054"])); // no [Lucemon] under it
        g.players[0].trash = vec!["T-SGDL6".into()]; // a payoff, but NOT a [Lucemon] cost source
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-054".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::default(),
            },
            When::WouldLeaveSelf,
            None,
            None,
            None,
            &no_answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no [Lucemon] cost source → the effect is skipped"
        );
    }

    // REVERT-PROOF: "[Lucemon]" in brackets is an EXACT card-name reference (§2-3-1-2). A card named
    // "Lucemon: Satan Mode" (a substring "ルーチェモン" match, but NOT the exact name "ルーチェモン") is NOT a
    // valid cost source. With only a colon-variant in the trash and no base-"ルーチェモン" cost source
    // anywhere, the whole "you may" is skipped. Reverting `name_is`→`name_contains` makes the
    // colon-variant wrongly qualify and the effect no longer skips.
    #[test]
    fn would_leave_colon_variant_is_not_an_exact_lucemon_cost_source() {
        let reg = Registry::new(vec![&CARD, &SATAN]);
        let no_answers: [Answer; 0] = [];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-054"])); // no [Lucemon] under it
        // Only a "Lucemon: Satan Mode"-named card in the trash: its name CONTAINS "ルーチェモン" but is NOT
        // exactly "ルーチェモン", so it can't pay the "by returning 1 [Lucemon]" cost.
        g.players[0].trash = vec!["T-SATAN".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-054".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::default(),
            },
            When::WouldLeaveSelf,
            None,
            None,
            None,
            &no_answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a colon-variant ('Lucemon: Satan Mode') is NOT an exact [Lucemon] cost source → skipped"
        );
    }
}
