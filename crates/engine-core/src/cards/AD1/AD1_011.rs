//! AD1-011 Paildramon（パイルドラモン） — Digimon / Blue・Green / Lv.5 / DP 8000 / play 8 / Ultimate / Free /
//!   [Dragonkin]/[Hero].
//! Digivolve (standard): Blue・Green Lv.4: Cost 4.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[Free]/[Hero] trait: Cost 3
//!   [DNA Digivolve] Blue Lv.4 + green Lv.4: Cost 0
//! [Effect]
//!   ＜Partition (blue Lv.4 & green Lv.4)＞
//!   [When Digivolving] Until your opponent's turn ends, this Digimon can't be deleted in battle.
//!     Then, if DNA digivolving, this Digimon's attack target can't change for the turn.
//!   [When Attacking] This Digimon may digivolve into a Digimon card with [Imperialdramon] in its
//!     name in the hand with the digivolution cost reduced by 2.
//! [Inherited] ＜Partition (blue Lv.4 & green Lv.4)＞ (When this Digimon with each of the specified
//!   digivolution cards would leave the battle area other than by your effects or a battle, you may
//!   play 1 each of the specified cards without paying the costs.)
//! [Security] (none)
//! Q&A: (no official Q&A for this card)
//!
//! Q&A references: Q2397, Q2280, Q6081.

use crate::card_query::catalog::ad1_011 as query;
use crate::cards::prelude::*;

/// The ＜Partition (blue Lv.4 & green Lv.4)＞ spec-set — shared by the printed top icon and the
/// inherited keyword grant (one source of truth for both boxes).
static SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[Color::Blue],
        level: Some(4),
        name: None,
    },
    PartitionSpec {
        colors: &[Color::Green],
        level: Some(4),
        name: None,
    },
];

use crate::decision::prompt::catalog::ad1_011::IMPERIAL_GATE;
use crate::decision::prompt::catalog::ad1_011::IMPERIAL_PICK;

/// SDC `[Digivolve] Lv.4 w/[Free] …: Cost 3` — [Free] is the printed ATTRIBUTE (§2-6), never a
/// trait, so the line matches on `CardDef::attribute` (a `traits` gate would silently never match).
fn lv4_free(d: &LiveCard<'_>) -> bool {
    d.is_level(4) && crate::card_query::catalog::ad1_011::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]` (mandatory): battle-deletion immunity until the opponent's turn ends;
/// then, if DNA digivolving, "this Digimon's attack target can't change" for the turn
/// (`common::attack_target_lock_for`, the grant form of the lock).
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "Until your opponent's turn ends": granted on your own turn that's the NEXT turn's end
    // (`UntilNextTurn`); fired during the opponent's turn it's the CURRENT turn's end.
    let duration = if ctx.game.turn() == ctx.controller {
        Duration::UntilNextTurn
    } else {
        Duration::ThisTurn
    };
    let mut ops = vec![Op::GrantImmunity {
        targets: vec![me.clone()],
        immunity: Immunity::DeletionInBattle,
        duration,
    }];
    // "Then, if DNA digivolving, this Digimon's attack target can't change for the turn."
    // The GRANT form of the shared lock — "for the turn" is the `Duration` parameter,
    // the restriction itself is the one the inherited `[Your Turn]` boxes carry.
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        ops.push(attack_target_lock_for(me, Duration::ThisTurn));
    }
    Ok(Outcome::Sequence(ops))
}

/// `[When Attacking]` (optional): gate + pick over the hand's [Imperialdramon]-named Digimon
/// cards, then a requirement-respecting digivolve at cost − 2 (`Op::BlastDigivolve` re-validates
/// the printed lines against this Digimon's top; an unmet requirement is a no-op).
fn when_attacking_imperialdramon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.blast_digivolve_candidates(&me, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
    });
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&IMPERIAL_GATE, |ctx| {
        let Some(into) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &IMPERIAL_PICK,
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 2 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-011",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Blue],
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
        // [Special Digivolution Condition] Lv.4 w/[Hero] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] Lv.4 w/[Free] …: Cost 3 — [Free] is an ATTRIBUTE, so the
    // line needs the pred-only `ConditionalDigivolveFrom` (see `lv4_free`).
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: None,
        from_pred: Some(lv4_free),
        cost: 3,
        condition: |_| true,
    }],
    // [DNA Digivolve] Blue Lv.4 + green Lv.4: Cost 0.
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::HERO],
    properties: &[Property::Partition { specs: &SPECS }],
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
                "[When Digivolving] Until your opponent's turn ends, this Digimon can't be deleted in battle. Then, if DNA digivolving, this Digimon's attack target can't change for the turn.",
                "【進化時】相手のターン終了まで、このデジモンはバトルで消滅しない。その後、ジョグレス進化していたなら、ターン終了まで、このデジモンのアタックの対象は変更されない。",
                "【進化時】在對方回合結束前，此數碼寶貝在對戰中不會消滅。之後，若進行合體進化，在回合結束前，此數碼寶貝的攻擊對象無法變更。",
                "【进化时】直到对方的回合结束为止，此数码宝贝不会因战斗而被消灭。此后，若进行了合步进化，则直到回合结束为止，此数码宝贝的攻击对象不会被变更。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon may digivolve into a Digimon card with [Imperialdramon] in its name in the hand with the digivolution cost reduced by 2.",
                "【アタック時】このデジモンを手札の名称に「インペリアルドラモン」を含むデジモンカードに支払う進化コスト-2で進化できる。",
                "【攻擊時】此數碼寶貝可以耗費進化消耗值-2進化成手牌中名稱包含「帝皇龍甲獸」的數碼寶貝卡。",
                "【攻击时】可以将此数码宝贝以需支付的进化费用-2进化成手牌中的名称中包含“帝皇龙甲兽”的数码宝贝卡牌。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_imperialdramon(ctx),
            },
        ),
    ],
    // [Inherited] ＜Partition (blue Lv.4 & green Lv.4)＞ — the NEW-4 keyword grant onto the HOST
    // (same `SPECS` as the printed icon); `partition_reaction` reads it via `collect_modifiers`.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Partition { specs: &SPECS })],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DNA / digivolve sources.
    static BLU4: CardDef = CardDef {
        number: "T-BLU4",
        name: "Blufourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GRN4: CardDef = CardDef {
        number: "T-GRN4",
        name: "Grnfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // SDC probes: a [Free] Lv.4 (matches the pred), a [Hero]-trait non-Free Lv.4 (trait line
    // only), and a [Free] Lv.5 (wrong level).
    static FREE4: CardDef = CardDef {
        number: "T-FREE4",
        name: "Freefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HERO4: CardDef = CardDef {
        number: "T-HERO4",
        name: "Herofourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    static FREE5: CardDef = CardDef {
        number: "T-FREE5",
        name: "Freefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Free,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // The bigger opponent (Paildramon loses the battle → the immunity is load-bearing).
    static BIG10: CardDef = CardDef {
        number: "T-BIG10",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An opposing ＜Blocker＞ (unsuspended → eligible unless the attack's target can't change).
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // The [When Attacking] hand target — accepts Paildramon (blue Lv.5) at printed cost 4.
    static IMPD: CardDef = CardDef {
        number: "T-IMPD",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A small suspended attack target.
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The inherited-Partition host (prints NO Partition icon of its own).
    static HOST6: CardDef = CardDef {
        number: "T-HOST6",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 8000);
        assert_eq!(CARD.play_cost, 8);
        // Two dual-colour OR-lines + the [Hero]-trait SDC line.
        assert_eq!(CARD.digivolve.len(), 3);
        assert_eq!(CARD.digivolve[2].traits, &["ヒーロー"]);
        assert_eq!(CARD.digivolve[2].cost, 3);
        // The [Free] SDC half is ATTRIBUTE-gated (a trait gate would silently never match).
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let line = &CARD.conditional_digivolve_from[0];
        assert_eq!(line.cost, 3);
        let pred = line.from_pred.expect("the [Free] pred");
        assert!(
            pred(&LiveCard::loose(&FREE4)),
            "a [Free] Lv.4 matches the attribute pred"
        );
        assert!(
            !pred(&LiveCard::loose(&HERO4)),
            "a non-Free Lv.4 rides the trait line only"
        );
        assert!(
            !pred(&LiveCard::loose(&FREE5)),
            "a [Free] Lv.5 fails the level gate"
        );
        // [DNA Digivolve] Blue Lv.4 + green Lv.4: Cost 0.
        assert_eq!(CARD.dna.len(), 1);
        assert_eq!(CARD.dna[0].cost, 0);
        assert_eq!(CARD.dna[0].left.color, Some(Color::Blue));
        assert_eq!(CARD.dna[0].right.color, Some(Color::Green));
        // ＜Partition (blue Lv.4 & green Lv.4)＞ — printed icon + the inherited grant share SPECS.
        let specs = CARD
            .properties
            .iter()
            .find_map(|p| match p {
                Property::Partition { specs } => Some(*specs),
                _ => None,
            })
            .expect("Partition icon");
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].colors, &[Color::Blue]);
        assert_eq!(specs[0].level, Some(4));
        assert_eq!(specs[1].colors, &[Color::Green]);
        assert_eq!(CARD.persistent.len(), 1);
        assert_eq!(CARD.persistent[0].active_at, ActiveAt::Inherited);
    }

    // Pure: DNA digivolving grants BOTH the battle immunity and the no-switch approximation;
    // a normal digivolve grants the immunity ONLY (revert the `dna: true` gate → this fails).
    #[test]
    fn when_digivolving_dna_gate_and_turn_aware_duration() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-011"]));
        let dna_event = crate::LiveEvent::Digivolved {
            iid: 1,
            dna: true,
            from_trash: false,
            by_effect: false,
            levels: None,

            source_was_digimon: false,
        };
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-011".into()),
            0,
            dna_event.clone(),
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        );
        match when_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::GrantImmunity {
                            immunity: Immunity::DeletionInBattle,
                            duration: crate::DurationData::UntilNextTurn,
                            ..
                        }
                    )),
                    "own turn: the battle immunity runs until the opponent's turn ends, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::Restrict {
                            iid: expected_instance_0,
                            restriction: Restriction::AttackTargetChange,
                            duration: crate::DurationData::ThisTurn,
                        } if expected_instance_0.eq(&ctx.game.test_reference(1)))),
                    "DNA digivolving locks this attacker's target for the turn, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
        // Normal digivolve: the immunity only.
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-011".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        );
        match when_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::GrantImmunity { .. }))
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::Restrict { .. })),
                    "no attack-target lock without DNA digivolving, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
        // Fired during the OPPONENT's turn: "until your opponent's turn ends" = this turn's end.
        g.turn = 1;
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-011".into()),
            0,
            dna_event,
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        );
        match when_digivolving(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::GrantImmunity {
                        duration: crate::DurationData::ThisTurn,
                        ..
                    }
                )),
                "opponent's turn: the wording is the CURRENT turn's end, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Engine (DNA): blue Lv.4 + green Lv.4 DNA digivolve at cost 0; the result attacks a bigger
    // Digimon past an unsuspended ＜Blocker＞ with NO block offer — a block IS a §12-1-1 target
    // switch, so the "attack target can't change for the turn" grant removes the offer — loses the
    // battle and SURVIVES (the battle immunity). Reverting either grant fails this test.
    #[test]
    fn engine_dna_digivolve_grants_immunity_and_suppresses_the_block() {
        let reg = Registry::new(vec![&CARD, &BLU4, &GRN4, &BIG10, &BLK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLU4"]));
        g.players[0].battle.push(inst(2, &["T-GRN4"]));
        g.players[0].hand = vec!["AD1-011".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // the §8-2-3 DNA draw
        let mut big = inst(10, &["T-BIG10"]);
        big.suspended = true; // a legal §11-2-7-1 attack target
        g.players[1].battle.push(big);
        g.players[1].battle.push(inst(11, &["T-BLK"])); // unsuspended ＜Blocker＞
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            }),
            StepResult::Idle,
            "the [When Digivolving] box has no prompts"
        );
        let c = e.committed();
        assert_eq!(c.memory, 5, "[DNA Digivolve] … : Cost 0 — nothing paid");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 50),
            "the DNA result is on the field"
        );
        // §8-2-2-1-7: the DNA result may attack. The target lock suppresses the block offer, so
        // the whole attack resolves in ONE act; 8000 vs 10000 loses, the immunity saves it.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 50,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle,
            "no block offer — the DNA rider locked this attacker's target for the turn"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 50),
            "Paildramon lost the battle but can't be deleted in battle"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the winner survives"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 11 && i.suspended),
            "the Blocker never blocked"
        );
    }

    // Engine (normal digivolve): the immunity is granted but the target lock is NOT — the
    // opposing ＜Blocker＞ still gets its offer (reverting the `dna` gate makes the grant
    // unconditional and suppresses the offer → AwaitDecision fails).
    #[test]
    fn engine_normal_digivolve_immunity_only_block_still_offered() {
        let reg = Registry::new(vec![&CARD, &BLU4, &BIG10, &BLK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLU4"]));
        g.players[0].hand = vec!["AD1-011".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // the §8-1-3 draw
        let mut big = inst(10, &["T-BIG10"]);
        big.suspended = true;
        g.players[1].battle.push(big);
        g.players[1].battle.push(inst(11, &["T-BLK"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 2, "the printed blue Lv.4 line costs 4");
        // Not DNA digivolving → the ＜Blocker＞ offer is alive (the attack pauses).
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "a normal digivolve grants no target lock — the block offer pauses"
        );
        // Decline the block; the battle proceeds and the immunity still saves the loser.
        let mut r = e.answer_choice(Answer::Iids(vec![]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("AD1-011")),
            "the battle immunity saved Paildramon from the lost battle"
        );
    }

    // A p1 [Main] Option that deletes battle iid 1 — the opponent-effect deletion driver
    // (the ＜Partition＞ carve-out is "other than by your effects or a battle", so the leave
    // must be caused by the OPPONENT for the play to be offered).
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // Inherited ＜Partition＞ (the NEW-4 grant): a HOST with Paildramon buried plus a blue Lv.4
    // and a green Lv.4 in its stack is deleted by an OPPONENT effect → the granted icon offers
    // the §16-29 play; both specified under-cards land for free.
    #[test]
    fn inherited_partition_offers_the_play_on_the_host() {
        let reg = Registry::new(vec![&CARD, &BLU4, &GRN4, &HOST6, &KILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — p1 drives the deletion
        g.memory = -5;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-BLU4", "T-GRN4", "AD1-011", "T-HOST6"]));
        g.players[1].hand = vec!["T-KILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            // The only surfaced choice is p0's all-or-nothing <Partition> yes/no.
            r = match e.decision().unwrap().kind.selection_kind() {
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(kind);
                    e.answer_choice(answer)
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host still leaves (§16-29 is non-preventing)"
        );
        let names: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(|c| c.as_str()))
            .collect();
        assert_eq!(
            c.players[0].battle.len(),
            2,
            "both specified under-cards were played for free, got {names:?}"
        );
        assert!(names.contains(&"T-BLU4") && names.contains(&"T-GRN4"));
    }

    // `[When Attacking]`: the labeled gate + pick digivolves into the hand's
    // [Imperialdramon]-named card at its printed cost − 2 (4 − 2 = 2), mid-attack; the attack
    // then resolves with the new 12000-DP top.
    #[test]
    fn engine_when_attacking_digivolves_into_imperialdramon_at_minus_two() {
        let reg = Registry::new(vec![&CARD, &IMPD, &SMALL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-011"]));
        g.players[0].hand = vec!["T-IMPD".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // the §8-1-3 draw
        let mut sm = inst(10, &["T-SM"]);
        sm.suspended = true;
        g.players[1].battle.push(sm);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let (mut saw_gate, mut saw_pick) = (false, false);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                assert_eq!(
                    e.decision()
                        .unwrap()
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(label.as_ref()),
                    Some(IMPERIAL_GATE.text()),
                    "the gate is labeled"
                );
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        label.as_ref(),
                        Some(IMPERIAL_GATE.text()),
                        "the gate is labeled"
                    );
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(label.as_ref(), Some(IMPERIAL_PICK.text()));
                    saw_pick = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate && saw_pick, "gate then pick (the ST17-09 shape)");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the attacker persisted through the digivolve");
        assert_eq!(
            me.stack(),
            vec!["AD1-011".to_string(), "T-IMPD".to_string()],
            "the hand card stacked on top mid-attack"
        );
        assert_eq!(c.memory, 1, "printed cost 4 − 2 = 2 paid");
        assert_eq!(c.players[0].hand.len(), 1, "the §8-1-3 digivolve draw");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 12000-DP top won the battle"
        );
    }

    // `[When Attacking]` with no [Imperialdramon] in hand: no gate, the attack just resolves.
    #[test]
    fn engine_when_attacking_without_target_is_silent() {
        let reg = Registry::new(vec![&CARD, &SMALL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-011"]));
        g.players[0].hand = vec!["T-FILL".into()];
        let mut sm = inst(10, &["T-SM"]);
        sm.suspended = true;
        g.players[1].battle.push(sm);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle,
            "no candidates → the optional digivolve is skipped without a gate"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "8000 vs 3000 — the plain battle still resolves"
        );
    }

    #[test]
    fn engine_when_attacking_does_not_offer_ineligible_imperialdramon() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_ex3_063::CARD,
            &IMPD,
            &SMALL,
            &FILL,
        ]);
        for (target, blocked) in [("EX3-063", false), ("T-IMPD", true)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 3;
            g.next_iid = 50;
            let mut host = inst(1, &["AD1-011"]);
            if blocked {
                host.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].battle.push(host);
            g.players[0].hand = vec![target.into()];
            let mut small = inst(10, &["T-SM"]);
            small.suspended = true;
            g.players[1].battle.push(small);
            let mut e = Engine::new(g, &reg);

            assert_eq!(
                e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10)
                }),
                StepResult::Idle,
                "no offer for {target}: an unmatched line or source restriction forbids evolution"
            );
            let c = e.committed();
            assert_eq!(
                c.players[0].battle[0].stack_top().map(String::as_str),
                Some("AD1-011")
            );
            assert_eq!(c.memory, 3);
            assert!(c.players[0].hand.iter().any(|card| card.number() == target));
            assert!(
                !c.players[1].battle.iter().any(|i| i.iid == 10),
                "the attack still resolves"
            );
        }
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source deliberately FAILS every printed
    // requirement, so the line that got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "Freemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            attribute: Attribute::Free,
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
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
        g.players[0].hand = vec!["AD1-011".into()];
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
            Some("AD1-011"),
            "digivolved onto the source"
        );
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PAD1011A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PAD1011A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PAD1011B",
            name: "Partmon1B",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PAD1011F",
            name: "Partmon1F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PAD1011BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &["PAD1011F", "PAD1011A1", "PAD1011A2", "PAD1011B", "AD1-011"],
        ));
        g.players[1].battle.push(mk(20, &["PAD1011BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PAD1011A1".to_string())
                    && options.contains(&"PAD1011A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| card.as_str() == "PAD1011A1" || card.as_str() == "PAD1011A2")
                        .cloned()
                        .collect();
                    let chosen = options.iter().position(|card| card == "PAD1011A2").unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PAD1011A1".to_string(), "PAD1011A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PAD1011A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PAD1011A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PAD1011B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
