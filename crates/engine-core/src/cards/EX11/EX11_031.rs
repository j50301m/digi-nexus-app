//! EX11-031 Vespamon（ヴェスパモン） — Digimon / Green·Black / Lv.5 / DP 8000 / play cost 8 / Ultimate / Virus /
//!   [Cyborg]/[X Antibody]/[Royal Base]/[LIBERATOR].
//! Digivolve: Green·Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Royal Base] trait: Cost 3.
//! [Effect]
//!   {Security} [Opponent's Turn] All of your [Royal Base] trait Digimon gain ＜Blocker＞.
//!   [On Play] [When Digivolving] For each of your face-up security cards, suspend 1 of your
//!     opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their
//!     turn ends.
//!   (Rule) Trait: Has [Insectoid] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your [Royal Base] trait Digimon would leave the battle
//!     area other than by your effects, by flipping your top face-up security card face down, 1 of
//!     those Digimon doesn't leave.
//! [Security] (none)
//! Q&A: Q5837 — the [On Play][When Digivolving] "can't unsuspend" MAY be given to a DIFFERENT card
//!   from the one(s) suspended (so the suspend pool and the lock pick are separate picks over the
//!   opponent's Digimon/Tamer pool — the EX10-054/Q5138 idiom).

use crate::card_query::catalog::ex11_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_031::FLIP_GATE;
use crate::decision::prompt::catalog::ex11_031::SKIP_PICK;
use crate::decision::prompt::catalog::ex11_031::SUSPEND_PICK;

/// "All of your Digimon with the [Royal Base] trait" — the {Security} ＜Blocker＞ recipients.
fn rb_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex11_031::TRAIT_EXACT_ROYAL_BASE.matches(&d)
}
/// The opponent's own battle-area Digimon/Tamer iids (the suspend / can't-unsuspend pool).
fn opp_own_targets(ctx: &Ctx) -> Vec<Iid> {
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

/// `[On Play]`/`[When Digivolving]`: suspend N opponent Digimon/Tamers (N = your face-up security
/// count), then 1 of theirs can't unsuspend (Q5837 — a separate pick).
fn suspend_per_faceup_then_lock(ctx: &Ctx) -> RunResult {
    let n = ctx.game.security_face_up(ctx.controller).count();
    let lock = |ctx: &Ctx| -> RunResult {
        let pool = opp_own_targets(ctx);
        if pool.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(
            match ctx
                .pick_from_iids_prompt(pool, 1, 1, &SKIP_PICK)?
                .first()
                .cloned()
            {
                Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                    iid,
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                }]),
                None => Outcome::Nothing,
            },
        )
    };
    if n == 0 {
        return lock(ctx);
    }
    let mut ops: Vec<Op> = Vec::new();
    // "For each of your face-up security cards, suspend 1 …" carries no "may" — forced at N
    // (§15-1-5), fewer only when the board holds fewer (§1-3-2).
    let pool = opp_own_targets(ctx);
    if !pool.is_empty() {
        let picks = ctx.pick_from_iids_prompt(pool, n as u8, n as u8, &SUSPEND_PICK)?;
        let mut batch_targets = Vec::new();
        for iid in &picks {
            batch_targets.push(iid.clone());
        }
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    Ok(if ops.is_empty() {
        lock(ctx)?
    } else {
        Outcome::then_sequence(ops, move |ctx, _| lock(ctx))
    })
}

/// Inherited `[All Turns][OPT]` `When::WouldLeaveBoard`: when ANY of the controller's [Royal Base]
/// Digimon would leave other than by your effects, flip the top face-up security card face down to
/// keep the current leaver (BT23-043 idiom).
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (m.by_player != Some(ctx.controller))
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon && d.matches_trait(&query::TRAIT_EXACT_ROYAL_BASE))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&FLIP_GATE),
        payment: CostPlan::One(CostPart::FlipOwnSecurityFaceDown),
        benefit: &EffectStage::Process(|ctx, input| {
            common::prevent_one_leave(ctx, input.captured())
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "EX11-031",
    name: "ヴェスパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] Lv.4 w/[Royal Base] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["昆虫型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] For each of your face-up security cards, suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】自分の表向きのセキュリティ1枚ごとに、相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】我方安全區每有1張正面朝上的卡片，使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】我方每持有1张正面朝上的安防卡牌，将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Royal Base] trait Digimon would leave the battle area other than by your effects, by flipping your top face-up security card face down, 1 of those Digimon doesn't leave.",
                "【お互いのターン】[ターンに1回]特徴に「ローヤルベース」を持つ自分のデジモンが自分の効果以外でバトルエリアを離れるとき、自分の表向きのセキュリティを上から1枚裏向きにすることで、そのデジモン1体は離れない。",
                "【雙方回合】［每回合1次］我方擁有「皇家基地」特徵的數碼寶貝因我方效果以外的原因即將離開戰鬥區時，從我方安全區上面將1張正面朝上的卡片翻成背面朝上，其中1隻數碼寶貝即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“皇家基地”特征的数码宝贝因我方效果以外的方式将要离开战斗区时，可将我方安防区最上方1张正面朝上的卡牌变为正面朝下，并使其中的1只数码宝贝不会离开。",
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
                run: |ctx| suspend_per_faceup_then_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_per_faceup_then_lock(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(rb_field_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Base] top (a suspend/lock isn't relevant here; used for {Security} + inherited rescue).
    static RB5: CardDef = CardDef {
        number: "T-RB5",
        name: "Rb5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    // A plain security filler card.
    static VAN: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon (a suspend/lock target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Tamer (a valid suspend/lock target).
    static OTAM: CardDef = CardDef {
        number: "T-OTAM",
        name: "Otammon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that removes the fixed iid 2 (an OPPONENT-effect leave for the inherited box).
    static DEL2: CardDef = CardDef {
        number: "T-DEL2",
        name: "Del2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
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
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "昆虫型"),
            "(Rule) Insectoid joins traits"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ローヤルベース"] && r.cost == 3)
        );
    }

    // A plain Green Lv.4 body — matches only the printed Green line (cost 4), so no line choice.
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same body off the digivolve registration, with the
    // "can't unsuspend" landing on the Digimon it just suspended — so the lock is observable: the
    // opponent's own unsuspend phase leaves it suspended.
    #[test]
    fn when_digivolving_suspends_and_the_lock_survives_their_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP, &OTAM, &VAN, &SRC4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["EX11-031".into()];
        g.players[0].deck = vec!["T-VAN".into(); 3];
        g.players[0].security = vec![SecCard::up(("T-VAN".to_string()).into())]; // 1 face-up → suspend 1
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].deck = vec!["T-VAN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]), // suspend (capped at the 1 face-up security card)
                Answer::Iids(vec![10]), // …and lock the same one
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
        assert_eq!(c.memory, 8 - 4, "the Green Lv.4 line cost 4");
        // Hand the turn over: their unsuspend phase must NOT unsuspend the locked Digimon.
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert_eq!(c.turn, 1, "it is their turn now");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "it could not unsuspend until their turn ends"
        );
    }

    // [On Play]: with 2 face-up security cards, suspend 2 opponent Digimon/Tamers, then lock 1.
    #[test]
    fn suspends_per_faceup_then_locks() {
        let reg = Registry::new(vec![&CARD, &OPP, &OTAM, &VAN]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-031".into()];
        g.players[0].security = vec![
            SecCard::up(("T-VAN".to_string()).into()),
            SecCard::up(("T-VAN".to_string()).into()),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // First pick = the up-to-2 suspend (max 2); second = the 1 lock (max 1).
                DecisionKind::ChooseDigimon { max, .. } => {
                    if max >= 2 {
                        e.answer_choice(Answer::Iids(vec![10, 11]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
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
                .is_some_and(|i| i.suspended)
        );
    }

    // With NO face-up security card, the whole box is skipped (nothing suspended).
    #[test]
    fn no_faceup_security_skips() {
        let reg = Registry::new(vec![&CARD, &OPP, &VAN]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-031".into()];
        g.players[0].security = vec![SecCard::down(("T-VAN".to_string()).into())];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "no face-up security → nothing suspended"
        );
    }

    // {Security} [Opponent's Turn]: while face up in security, the owner's RB Digimon gain ＜Blocker＞
    // on the opponent's turn only.
    #[test]
    fn security_grants_rb_blocker_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &RB5]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::up(("EX11-031".to_string()).into())];
        g.players[0].battle.push(inst(1, &["T-RB5"]));
        g.turn = 1; // the owner's opponent's turn
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞ on the opponent's turn"
        );
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "not on your own turn"
        );
    }

    // Inherited [All Turns][OPT]: a buried Vespamon rescues one of your [Royal Base] Digimon from an
    // opponent-effect delete by flipping the top face-up security card face down.
    #[test]
    fn inherited_rescues_royal_base_by_flip() {
        let reg = Registry::new(vec![&CARD, &RB5, &VAN, &DEL2]);
        let mut g = base();
        g.turn = 1; // the opponent acts
        // Carrier: an RB top over the buried EX11-031 (the inherited box source).
        g.players[0].battle.push(inst(1, &["EX11-031", "T-RB5"]));
        g.players[0].battle.push(inst(2, &["T-RB5"])); // the leaver (RB trait)
        g.players[0].security = vec![SecCard::up(("T-VAN".to_string()).into())];
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the RB Digimon didn't leave"
        );
        assert!(
            c.players[0].security.first().is_some_and(|s| !s.faceup),
            "the flip cost was paid from the inherited box"
        );
    }
}
