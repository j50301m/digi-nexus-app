//! BT11-041 Etemon（エテモン） — Yellow/Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Puppet], Virus.
//! Digivolve: Yellow/Black Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Sukamon] in name
//!         [On Play][When Digivolving] By trashing 1 card with [Sukamon] in its name in your hand or
//!           in this Digimon's digivolution cards, until the end of your opponent's turn, 1 of your
//!           opponent's Digimon gets -3000 DP and gains ＜Security Attack -1＞. (This Digimon checks 1
//!           fewer security cards.)
//! Inherited: [All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with
//!           [Sukamon] in its name, prevent that deletion.
//! Security: (none)
//!
//! - digivolve: printed Yellow/Black Lv.4 cost 4 line authored as TWO single-colour OR lines, PLUS
//!   the [Special Digivolution Condition] "[Digivolve] 3 from Lv.4 w/[Sukamon] in name" (level-4,
//!   name-contains [Sukamon], colour-agnostic, cost 3).
//!
//! References: Q2075, §15-7, §15-7-2.

use crate::card_query::catalog::bt11_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_041::TRASH_GATE;

use crate::decision::prompt::catalog::bt11_041::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt11_041::DELETE_COST_PICK;
use crate::decision::prompt::catalog::bt11_041::PREVENT_GATE;
use crate::decision::prompt::catalog::bt11_041::TRASH_PICK;

/// "a card with [Sukamon] in its name" — the trash-cost predicate (alias-aware contains, any type).
fn sukamon_name(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// Both players' field Digimon with [Sukamon] in their name, EXCLUDING `me` (Q2075: opp's count).
fn other_sukamon_targets(ctx: &Ctx, me: Iid) -> Vec<Iid> {
    let mut out = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if inst.iid() == me {
                continue;
            }
            // Field-Digimon TYPE off the printed top, NAME through the instance-aware single source so
            // an opponent Digimon CHANGED into [Sukamon] by M1 (BT11-043, Q2075) is a valid sacrifice.
            let is_sukamon = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon())
                && ctx.matches_name(&inst.iid(), &query::PRINTED_1);
            if is_sukamon {
                out.push(inst.iid());
            }
        }
    }
    out
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashOwnCard {
            sources: CostTrashSources::HandOrThisDigivolution,
            accept: sukamon_name,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // Benefit: 1 opponent Digimon -3000 DP + ＜Security Attack -1＞ until opp turn end.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::ModifyDp {
                    iid: target.clone(),
                    delta: -3000,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                },
                Op::GrantKeyword {
                    targets: vec![target],
                    keyword: Kw::SecurityAttack(-1),
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                },
            ]))
        }),
    }),
};

static INHERITED_WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                other_sukamon_targets(ctx, host)
            },
            read: None,
            prompt: &DELETE_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-041",
    name: "エテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Sukamon] in name.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【進化時】【登場時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By trashing 1 card with [Sukamon] in its name in your hand or in this Digimon's digivolution cards, until the end of your opponent's turn, 1 of your opponent's Digimon gets -3000 DP and gains ＜Security Attack -1＞. (This Digimon checks 1 fewer security cards.)",
                "【登場時】【進化時】自分の手札かこのデジモンの進化元から、名称に「スカモン」を含むカード1枚を破棄することで、次の相手のターン終了まで、相手のデジモン1体をDP-3000し、≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
                "【進化時】【登場時】從我方手牌或此數碼寶貝的進化元中，廢除1張名稱包含「大便獸」的卡片，在下一個對方回合結束前，對方1隻數碼寶貝的DP值-3000，並造成《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【登场时】【进化时】可从我方的手牌或此数码宝贝的进化源中，丢弃1张名称中包含“大便兽”的卡牌，直到下个对方的回合结束为止，对方1只数码宝贝的DP-3000，并给与其《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with [Sukamon] in its name, prevent that deletion.",
                "【お互いのターン】このデジモンが消滅するとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKA_CARD: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ABNORMAL],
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
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: trash a [Sukamon]-name card from hand → debuff an opponent Digimon.
    #[test]
    fn on_play_trashes_sukamon_from_hand_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &SUKA_CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-041".into(), "T-SUKA".into()]; // a [Sukamon] card to trash
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the debuff target (5000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options
                        .iter()
                        .position(|c| c == "T-SUKA")
                        .expect("cost card");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SUKA"),
            "the [Sukamon] card was trashed as the cost"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent Digimon got -3000 DP (5000 → 2000)"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "＜Security Attack -1＞ granted"
        );
    }

    // No [Sukamon] card anywhere → the whole effect does nothing (§15-7-2 unpayable cost).
    #[test]
    fn on_play_no_sukamon_card_no_effect() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-041".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "no cost paid → no debuff"
        );
    }

    // Inherited prevent: identical mechanism to BT11-040 — delete 1 other [Sukamon] to prevent.
    #[test]
    fn inherited_prevent_by_deleting_other_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKA_CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        // p0's Etemon (7000) with a BT11-041 buried (its inherited prevent). 2-card stack, suspended.
        g.players[0]
            .battle
            .push(inst(1, &["BT11-041", "T-SUKA"], true)); // top = Sukamon-name? No.
        // The carrier top is "Sukamon" (T-SUKA) → name-contains [Sukamon] for the cost pool? The
        // OTHER target is the opponent's Sukamon below.
        g.players[1].battle.push(inst(20, &["T-SUKA"], false)); // opponent's [Sukamon] → cost target
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "prevent gate offered");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier survived"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the other [Sukamon] was deleted as the cost"
        );
    }

    // M1 cross-interaction (Q2075): an opponent Digimon CHANGED into [Sukamon] by an override buff is a
    // valid cost target. Revert `other_sukamon_targets` to printed `name_contains` and this FAILS:
    // "Oppmon" isn't a printed [Sukamon], so the prevent would never be offered.
    #[test]
    fn inherited_prevent_targets_m1_overridden_sukamon() {
        let reg = Registry::new(vec![&CARD, &SUKA_CARD, &BIG, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-041", "T-SUKA"], true));
        // The opponent's "Oppmon" overridden to original name [Sukamon] (M1) — a valid cost target.
        let mut foe = inst(20, &["T-OPP"], false);
        foe.buffs_mut().push(crate::Buff::rule(
            crate::BuffKind::OverrideCardInfo {
                name: Some("スカモン".to_string()),
                colors: Vec::new(),
                base_dp: None,
            },
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(foe);
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "prevent gate offered (the overridden Digimon counts as [Sukamon])"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier survived"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the overridden [Sukamon] was deleted as cost"
        );
    }

    // effects[1] [When Digivolving]: digivolving into Etemon shares the same body — trashes a
    // [Sukamon] hand card as the cost and debuffs an opponent.
    // A [Sukamon] digivolution card that bars effects from trashing it (the [X Antibody]
    // inherited clause shape, `UnderCardGuard::NameIs`) — still a legal cost candidate.
    static GUARDED_SUKA: CardDef = CardDef {
        number: "T-GSUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("スカモン") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2 / §15-7-3 (Q2006 / Q1923): the chosen cost card is a guarded [Sukamon] in
    // this Digimon's digivolution cards, so the "by trashing" cost was NOT performed ⇒ the
    // opponent's Digimon keeps its DP (no debuff pick is even asked).
    #[test]
    fn a_guarded_digivolution_sukamon_withholds_the_debuff() {
        static SRC4Y_G: CardDef = CardDef {
            number: "T-SRC4Y",
            name: "Src4y",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4Y_G, &GUARDED_SUKA, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        // The digivolve source already carries a guarded [Sukamon] — after the digivolve it is the
        // ONLY payable cost candidate (nothing named [Sukamon] is left in hand).
        g.players[0]
            .battle
            .push(inst(1, &["T-GSUKA", "T-SRC4Y"], false));
        g.players[0].hand = vec!["BT11-041".into()];
        g.players[0].deck = vec!["T-SRC4Y".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let dp_before = crate::effective_dp(&g, &reg, 10);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => {
                    panic!("no debuff target may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 40, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack().iter().any(|x| x == "T-GSUKA")),
            "the guarded [Sukamon] stayed in the stack"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            dp_before,
            "§15-7-3: the cost was not performed ⇒ no debuff"
        );
    }

    #[test]
    fn when_digivolving_trashes_sukamon_debuffs_opponent() {
        static SRC4Y: CardDef = CardDef {
            number: "T-SRC4Y",
            name: "Src4y",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4Y, &SUKA_CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC4Y"], false));
        g.players[0].hand = vec!["BT11-041".into(), "T-SUKA".into()];
        g.players[0].deck = vec!["T-SUKA".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options
                        .iter()
                        .position(|c| c == "T-SUKA")
                        .expect("cost card");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SUKA"),
            "the [Sukamon] hand card was trashed as the cost"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent got -3000 DP off the [When Digivolving] box"
        );
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("スカモン") && r.level == Some(4) && r.cost == 3),
            "[Digivolve] 3 from Lv.4 w/[Sukamon] in name line present"
        );
    }

    // §15-7-2 (Q5599): the other [Sukamon] can't be deleted by effects, so the prevention's
    // cost goes unpaid and the carrier is deleted anyway.
    #[test]
    fn an_undeletable_sukamon_lets_the_carrier_be_deleted() {
        let reg = Registry::new(vec![&CARD, &SUKA_CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT11-041", "T-SUKA"], true));
        let mut sac = inst(20, &["T-SUKA"], false);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(sac);
        g.players[1].battle.push(inst(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 40, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the immune [Sukamon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier was deleted"
        );
    }

    #[test]
    fn declining_the_hand_cost_leaves_the_opponent_unchanged() {
        let reg = Registry::new(vec![&CARD, &SUKA_CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-041".into(), "T-SUKA".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, vec!["T-SUKA"]);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 5000);
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            10,
            Property::SecurityAttack(-1)
        ));
    }
}
