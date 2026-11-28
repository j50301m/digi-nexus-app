//! BT9-082 Ordinemon（オルディネモン） — Purple/Yellow Digimon, Lv.7, DP 15000, play cost 15, Mega, [Fallen Angel],
//! Virus.
//! Digivolve: Purple/Yellow Lv.6: Cost 6.
//! Effect: [Special Digivolution Condition] [DNA Digivolve] 0 from purple Lv.6 + yellow Lv.6
//!         [When Digivolving] When DNA digivolving, delete 1 of your opponent's level 6 or higher
//!         Digimon and all of their level 5 or lower Digimon. For each Digimon deleted by this effect,
//!         ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)
//!         [On Deletion] You may trash the top card of your security stack to play this card without
//!         paying its memory cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_082::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_082::REPLAY_GATE;

fn when_dna_digivolving(ctx: &Ctx) -> RunResult {
    // "When DNA digivolving" — only on a §8-2 DNA digivolution (ST9-05 idiom).
    let Event::Digivolved { dna: true, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let mut targets: Vec<Iid> = Vec::new();
    // "delete 1 of your opponent's level 6 or higher Digimon" — a labeled pick (if a target exists).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().min_level(6), false, &DELETE_PICK)?
    {
        targets.push(target);
    }
    // "and all of their level 5 or lower Digimon" — mass, every opponent level-≤5 Digimon.
    for iid in ctx.all_digimons(Filter::opponent_digimon().max_level(5)) {
        if !targets.contains(&iid) {
            targets.push(iid);
        }
    }
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let ops: Vec<Op> = Simultaneous::Delete { targets }.into_ops();
    let player = ctx.controller;
    // "For each Digimon deleted by this effect, ＜Recovery +1 (Deck)＞" — counted from what the
    // deletes REALLY did (an immune / evading / redirected target did not leave and doesn't count).
    Ok(Outcome::then_sequence(ops, move |_ctx, applied| {
        let n = u8::try_from(applied.deleted_count()).unwrap_or(u8::MAX);
        Ok(if n > 0 {
            Outcome::Sequence(vec![Op::ToSecurityFromDeck { player, n }])
        } else {
            Outcome::Nothing
        })
    }))
}

static ON_DELETION_REPLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.source_trash_index().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REPLAY_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let owner = ctx.controller;
            let Some(idx) = ctx.source_trash_index() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: owner,
                zone: Zone::Trash,
                index: idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-082",
    name: "オルディネモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
                "[When Digivolving] When DNA digivolving, delete 1 of your opponent's level 6 or higher Digimon and all of their level 5 or lower Digimon. For each Digimon deleted by this effect, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【進化時】ジョグレス進化していたとき、Lv.6以上の相手のデジモン1体とLv.5以下の相手のデジモン全てを消滅させる。この効果で消滅したデジモン1体ごとに、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
                "【進化時】合體進化時，消滅對方1隻Lv.6以上的數碼寶貝和全數Lv.5以下的數碼寶貝。以此效果每消滅1隻數碼寶貝，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【进化时】当进行了合步进化时，消灭对方1只Lv.6或更高等级的数码宝贝和对方所有等级不高于Lv.5的数码宝贝。通过此效果每消灭1只数码宝贝，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may trash the top card of your security stack to play this card without paying its memory cost.",
                "【消滅時】自分のセキュリティを上から1枚破棄することで、このカードをコストを支払わずに登場させる。",
                "【消滅時】從我方安全區最上面廢除1張卡片，這張卡片不需耗費消耗值即可登場。",
                "【消灭时】可丢弃我方安防区最上方的1张卡牌，并不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_dna_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_DELETION_REPLAY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE6: CardDef = CardDef {
        number: "T-P6",
        name: "Purplesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static YELLOW6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yellowsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OP6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [DNA Digivolve] 0 from purple Lv.6 + yellow Lv.6, then [When DNA digivolving] delete + recovery.
    #[test]
    fn dna_digivolve_deletes_and_recovers() {
        let reg = Registry::new(vec![&CARD, &PURPLE6, &YELLOW6, &OPP6, &OPP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 50;
        // Two Lv.6 sources (purple + yellow) for the DNA digivolve.
        g.players[0].battle.push(inst(1, &["T-P6"]));
        g.players[0].battle.push(inst(2, &["T-Y6"]));
        g.players[0].hand = vec!["BT9-082".into()];
        // Deck must cover the §8-1-3 digivolve draw (1) PLUS the ＜Recovery +1＞ ×3 (3) = 4 cards.
        g.players[0].deck = vec!["T-FILL".into(); 4]; // recovery + digivolve-draw source
        // Opponent: one Lv.6 (the pick) + two Lv.4 (all swept).
        g.players[1].battle.push(inst(10, &["T-OP6"]));
        g.players[1].battle.push(inst(11, &["T-OP4"]));
        g.players[1].battle.push(inst(12, &["T-OP4"]));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                } // the Lv.6 pick
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "a Lv.4 was swept"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the other Lv.4 was swept"
        );
        // 3 Digimon deleted → ＜Recovery +1＞ ×3.
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 3,
            "Recovery +1 per deleted Digimon (3)"
        );
    }

    // (§B-1d): one of the swept Lv.4s "can't be deleted by effects" — it is a target of
    // the delete but does NOT leave, so it is not "a Digimon deleted by this effect". The
    // continuation reads `applied.deleted_count()` = 2 ⇒ ＜Recovery +1＞ ×2, not ×3 (Q3827
    // reasoning). Revert-sensitive against counting the CHOSEN targets instead of the deleted ones.
    #[test]
    fn immune_target_does_not_count_toward_the_recovery() {
        let reg = Registry::new(vec![&CARD, &PURPLE6, &YELLOW6, &OPP6, &OPP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P6"]));
        g.players[0].battle.push(inst(2, &["T-Y6"]));
        g.players[0].hand = vec!["BT9-082".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(inst(10, &["T-OP6"]));
        g.players[1].battle.push(inst(11, &["T-OP4"]));
        let mut immune = inst(12, &["T-OP4"]);
        immune.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(immune);
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unprotected Lv.4 was swept"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the deletion-immune Lv.4 survives"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 2,
            "＜Recovery +1＞ only per Digimon REALLY deleted (2, not 3)"
        );
    }

    // [On Deletion]: trash the top security card to replay this Ordinemon from the trash for free.
    #[test]
    fn on_deletion_replays_from_trash_with_security_cost() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(17000),
            play_cost: CardNumber::new(17),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 50;
        // p0's Ordinemon (15000) attacks a 17000 blocker and dies → [On Deletion].
        g.players[0].battle.push(inst(1, &["BT9-082"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()]; // a security top to trash as cost
        let mut big = inst(10, &["T-BIG"]);
        big.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(big);
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-082")),
            "Ordinemon was replayed from the trash"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "the security top was trashed as the cost"
        );
    }

    // [On Deletion]: with NO security cards, the unpayable cost means the "may" is not offered.
    #[test]
    fn on_deletion_no_security_no_replay() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(17000),
            play_cost: CardNumber::new(17),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT9-082"]));
        g.players[0].security = vec![]; // no security → unpayable cost
        let mut big = inst(10, &["T-BIG"]);
        big.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "no replay gate without a payable security cost"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-082")),
            "Ordinemon was not replayed (cost unpayable)"
        );
    }
}
